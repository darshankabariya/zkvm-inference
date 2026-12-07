// The code that the card and the host share (crates/tensor-gpu/README.md). A function marked ZK_HD is
// compiled for both: by nvcc in cuda/bench.cu, and by the host's C++ compiler in ffi/host.cpp, whose
// functions crates/tensor-gpu/tests/agree.rs holds to the CPU prover of crates/tensor. So what a kernel
// computes is what the prover computes, not a look-alike: the bench's `check` compares each kernel with
// these functions run on the host, and the tests compare these functions with the prover.
#pragma once

#include <stddef.h>
#include <stdint.h>

#if defined(__CUDACC__)
#define ZK_HD __host__ __device__ __forceinline__
#else
#define ZK_HD inline
#endif

namespace zk {
typedef uint64_t u64;
typedef uint32_t u32;
typedef uint8_t u8;
}  // namespace zk
