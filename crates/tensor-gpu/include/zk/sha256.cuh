// SHA-256 (FIPS 180-4, section 6.2), as the commitment uses it: a row of the codeword is hashed as the
// little-endian bytes of its elements (crates/tensor/verify/src/sponge.rs, row_sha). The compression
// takes its 64 constants by pointer: the host's array below, or on the card a copy in constant memory
// made from the same list (cuda/bench.cu).
#pragma once

#include "common.cuh"

namespace zk {

// FIPS 180-4, section 4.2.2: the first 32 bits of the fractional parts of the cube roots of the first 64
// primes.
#define ZK_SHA256_K_LIST                                                                                    \
    0x428a2f98u, 0x71374491u, 0xb5c0fbcfu, 0xe9b5dba5u, 0x3956c25bu, 0x59f111f1u, 0x923f82a4u, 0xab1c5ed5u, \
        0xd807aa98u, 0x12835b01u, 0x243185beu, 0x550c7dc3u, 0x72be5d74u, 0x80deb1feu, 0x9bdc06a7u,         \
        0xc19bf174u, 0xe49b69c1u, 0xefbe4786u, 0x0fc19dc6u, 0x240ca1ccu, 0x2de92c6fu, 0x4a7484aau,         \
        0x5cb0a9dcu, 0x76f988dau, 0x983e5152u, 0xa831c66du, 0xb00327c8u, 0xbf597fc7u, 0xc6e00bf3u,         \
        0xd5a79147u, 0x06ca6351u, 0x14292967u, 0x27b70a85u, 0x2e1b2138u, 0x4d2c6dfcu, 0x53380d13u,         \
        0x650a7354u, 0x766a0abbu, 0x81c2c92eu, 0x92722c85u, 0xa2bfe8a1u, 0xa81a664bu, 0xc24b8b70u,         \
        0xc76c51a3u, 0xd192e819u, 0xd6990624u, 0xf40e3585u, 0x106aa070u, 0x19a4c116u, 0x1e376c08u,         \
        0x2748774cu, 0x34b0bcb5u, 0x391c0cb3u, 0x4ed8aa4au, 0x5b9cca4fu, 0x682e6ff3u, 0x748f82eeu,         \
        0x78a5636fu, 0x84c87814u, 0x8cc70208u, 0x90befffau, 0xa4506cebu, 0xbef9a3f7u, 0xc67178f2u

static const u32 SHA256_K[64] = {ZK_SHA256_K_LIST};

// FIPS 180-4, section 5.3.3: the initial hash value.
ZK_HD void sha256_init(u32 st[8]) {
    st[0] = 0x6a09e667u;
    st[1] = 0xbb67ae85u;
    st[2] = 0x3c6ef372u;
    st[3] = 0xa54ff53au;
    st[4] = 0x510e527fu;
    st[5] = 0x9b05688cu;
    st[6] = 0x1f83d9abu;
    st[7] = 0x5be0cd19u;
}

ZK_HD u32 rotr(u32 x, int n) { return (x >> n) | (x << (32 - n)); }
ZK_HD u32 bswap32(u32 x) { return (x >> 24) | ((x >> 8) & 0xff00u) | ((x << 8) & 0xff0000u) | (x << 24); }

// One block of 16 words (big-endian words of the message), with the message schedule kept to 16 words.
ZK_HD void sha256_compress(u32 st[8], const u32 block[16], const u32* K) {
    u32 w[16];
#pragma unroll
    for (int i = 0; i < 16; i++) w[i] = block[i];
    u32 a = st[0], b = st[1], c = st[2], d = st[3], e = st[4], f = st[5], g = st[6], h = st[7];
#pragma unroll
    for (int i = 0; i < 64; i++) {
        u32 wi;
        if (i < 16) {
            wi = w[i];
        } else {
            u32 w15 = w[(i - 15) & 15], w2 = w[(i - 2) & 15];
            u32 s0 = rotr(w15, 7) ^ rotr(w15, 18) ^ (w15 >> 3);
            u32 s1 = rotr(w2, 17) ^ rotr(w2, 19) ^ (w2 >> 10);
            wi = w[i & 15] + s0 + w[(i - 7) & 15] + s1;
            w[i & 15] = wi;
        }
        u32 S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
        u32 ch = (e & f) ^ (~e & g);
        u32 t1 = h + S1 + ch + K[i] + wi;
        u32 S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
        u32 maj = (a & b) ^ (a & c) ^ (b & c);
        u32 t2 = S0 + maj;
        h = g;
        g = f;
        f = e;
        e = d + t1;
        d = c;
        c = b;
        b = a;
        a = t1 + t2;
    }
    st[0] += a;
    st[1] += b;
    st[2] += c;
    st[3] += d;
    st[4] += e;
    st[5] += f;
    st[6] += g;
    st[7] += h;
}

// The two message words of an element: its eight little-endian bytes, read as big-endian words.
ZK_HD void sha256_words_of(u64 e, u32* w) {
    w[0] = bswap32((u32)e);
    w[1] = bswap32((u32)(e >> 32));
}

// The last block or two of a row of `total` elements, whose last `r` (below 8) elements are `rem`: the
// padding of FIPS 180-4, section 5.1.1.
ZK_HD void sha256_row_final(u32 st[8], const u64* rem, int r, u64 total, const u32* K) {
    u32 block[16];
#pragma unroll
    for (int i = 0; i < 16; i++) block[i] = 0;
    for (int i = 0; i < r; i++) sha256_words_of(rem[i], &block[2 * i]);
    block[2 * r] = 0x80000000u;
    u64 bits = total * 64;
    if (r == 7) {
        // 56 bytes and the 0x80 leave no room for the length: a block of padding follows.
        sha256_compress(st, block, K);
#pragma unroll
        for (int i = 0; i < 16; i++) block[i] = 0;
    }
    block[14] = (u32)(bits >> 32);
    block[15] = (u32)bits;
    sha256_compress(st, block, K);
}

// The digest as bytes, the state's words big-endian.
ZK_HD void sha256_bytes_of(const u32 st[8], u8 out[32]) {
    for (int i = 0; i < 8; i++) {
        out[4 * i] = (u8)(st[i] >> 24);
        out[4 * i + 1] = (u8)(st[i] >> 16);
        out[4 * i + 2] = (u8)(st[i] >> 8);
        out[4 * i + 3] = (u8)st[i];
    }
}

// SHA-256 of a row of `n` elements (sponge.rs, row_sha).
ZK_HD void sha256_row(const u64* row, u64 n, u32 st[8], const u32* K) {
    sha256_init(st);
    u64 full = n / 8;
    for (u64 k = 0; k < full; k++) {
        u32 block[16];
        for (int i = 0; i < 8; i++) sha256_words_of(row[8 * k + i], &block[2 * i]);
        sha256_compress(st, block, K);
    }
    sha256_row_final(st, row + 8 * full, (int)(n - 8 * full), n, K);
}

// SHA-256 of any bytes, for the tests of the compression against known digests.
inline void sha256_message(const u8* msg, u64 len, u8 out[32]) {
    u32 st[8];
    sha256_init(st);
    u64 k = 0;
    u32 block[16];
    for (; k + 64 <= len; k += 64) {
        for (int i = 0; i < 16; i++)
            block[i] = ((u32)msg[k + 4 * i] << 24) | ((u32)msg[k + 4 * i + 1] << 16) |
                       ((u32)msg[k + 4 * i + 2] << 8) | (u32)msg[k + 4 * i + 3];
        sha256_compress(st, block, SHA256_K);
    }
    u8 tail[128] = {0};
    u64 r = len - k;
    for (u64 i = 0; i < r; i++) tail[i] = msg[k + i];
    tail[r] = 0x80;
    u64 blocks = (r + 9 <= 64) ? 1 : 2;
    u64 bits = len * 8;
    for (int i = 0; i < 8; i++) tail[64 * blocks - 1 - i] = (u8)(bits >> (8 * i));
    for (u64 b = 0; b < blocks; b++) {
        for (int i = 0; i < 16; i++)
            block[i] = ((u32)tail[64 * b + 4 * i] << 24) | ((u32)tail[64 * b + 4 * i + 1] << 16) |
                       ((u32)tail[64 * b + 4 * i + 2] << 8) | (u32)tail[64 * b + 4 * i + 3];
        sha256_compress(st, block, SHA256_K);
    }
    sha256_bytes_of(st, out);
}

}  // namespace zk
