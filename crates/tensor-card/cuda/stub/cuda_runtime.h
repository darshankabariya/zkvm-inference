// For a syntax check of cuda/card.cu with clang on a machine without NVIDIA's toolkit (scripts/m20-local.sh):
// the attributes, built-ins and functions of CUDA's runtime that card.cu uses, declared from their documented
// names and signatures and written for this repository. Not NVIDIA's headers, and nothing is linked or run with
// it: on a card, card.cu is built by nvcc with the toolkit's own headers.
#pragma once

// On the card's side clang also defines the host's macros, and an x86-64 host says it has __float128
// (__SIZEOF_FLOAT128__). GCC's library then declares numeric_limits<__float128> in <limits>, which the card's
// target refuses; card.cu reaches <limits> through <mutex>. clang's CUDA runtime wrapper, left out here, keeps the
// library from __float128 in its own way; here the host's two macros are taken back on the card's side, before any
// header of the library is read (clang 18 with GCC 14's library on ubuntu-24.04, 8 Dec 2026).
#if defined(__CUDA_ARCH__)
#undef __SIZEOF_FLOAT128__
#undef __FLOAT128__
#endif

#include <stddef.h>
#include <stdint.h>

// nvcc defines __CUDACC__ itself; clang's CUDA headers, left out here, would. Without it ZK_HD of
// crates/tensor-gpu/include/zk/common.cuh marks no function for the card (as crates/tensor-gpu/cuda/stub does).
#ifndef __CUDACC__
#define __CUDACC__ 1
#endif

#define __global__ __attribute__((global))
#define __device__ __attribute__((device))
#define __host__ __attribute__((host))
#define __shared__ __attribute__((shared))
#define __constant__ __attribute__((constant))
#define __forceinline__ __inline__ __attribute__((always_inline))
#define __launch_bounds__(...) __attribute__((launch_bounds(__VA_ARGS__)))

// threadIdx, blockIdx, blockDim, gridDim and warpSize, from clang's own header.
#include <__clang_cuda_builtin_vars.h>

// clang's CUDA runtime wrapper, left out here, declares malloc and free for both sides before any other header,
// and its wrapper of <new> calls them; card.cu includes <algorithm>, <map> and <vector> after this header, so they
// are declared here as that wrapper declares them (as crates/tensor-gpu/cuda/stub does, for GCC 14's library).
#include <stdlib.h>
extern "C" {
__device__ void* malloc(size_t) __attribute__((nothrow)) __attribute__((malloc));
__device__ void free(void*) __attribute__((nothrow));
}

struct uint3 { unsigned x, y, z; };
struct dim3 {
  unsigned x, y, z;
  __host__ __device__ constexpr dim3(unsigned a = 1, unsigned b = 1, unsigned c = 1) : x(a), y(b), z(c) {}
};
__device__ void __syncthreads();
__device__ int __clzll(long long);
__device__ unsigned long long __umul64hi(unsigned long long, unsigned long long);
__device__ unsigned __umulhi(unsigned, unsigned);
typedef struct CUstream_st* cudaStream_t;
typedef struct CUmemPoolHandle_st* cudaMemPool_t;
enum cudaError_t { cudaSuccess = 0, cudaErrorMemoryAllocation = 2 };
enum cudaMemcpyKind { cudaMemcpyHostToHost, cudaMemcpyHostToDevice, cudaMemcpyDeviceToHost, cudaMemcpyDeviceToDevice, cudaMemcpyDefault };
enum cudaMemPoolAttr { cudaMemPoolReuseFollowEventDependencies = 1, cudaMemPoolAttrReleaseThreshold = 4, cudaMemPoolAttrReservedMemCurrent = 5, cudaMemPoolAttrUsedMemHigh = 8 };
struct cudaDeviceProp { char name[256]; size_t totalGlobalMem; int major, minor, multiProcessorCount; };
template <class T>
cudaError_t cudaMemcpyToSymbol(const T& symbol, const void* src, size_t count);
extern "C" {
cudaError_t cudaMalloc(void** p, size_t n);
cudaError_t cudaFree(void* p);
cudaError_t cudaMallocAsync(void** p, size_t n, cudaStream_t s);
cudaError_t cudaFreeAsync(void* p, cudaStream_t s);
cudaError_t cudaMemcpy(void* d, const void* s, size_t n, cudaMemcpyKind k);
cudaError_t cudaMemcpyAsync(void* d, const void* s, size_t n, cudaMemcpyKind k, cudaStream_t st = 0);
cudaError_t cudaMemsetAsync(void* d, int v, size_t n, cudaStream_t st = 0);
cudaError_t cudaGetDevice(int* d);
cudaError_t cudaDeviceSynchronize(void);
cudaError_t cudaDeviceGetDefaultMemPool(cudaMemPool_t* p, int d);
cudaError_t cudaMemPoolSetAttribute(cudaMemPool_t p, cudaMemPoolAttr a, void* v);
cudaError_t cudaMemPoolGetAttribute(cudaMemPool_t p, cudaMemPoolAttr a, void* v);
// Milestone M40: the pool trimmed, and the card's free and whole memory.
cudaError_t cudaMemPoolTrimTo(cudaMemPool_t p, size_t keep);
cudaError_t cudaMemGetInfo(size_t* free_bytes, size_t* total_bytes);
cudaError_t cudaGetLastError(void);
const char* cudaGetErrorString(cudaError_t e);
cudaError_t cudaGetDeviceProperties(cudaDeviceProp* p, int d);
unsigned __cudaPushCallConfiguration(dim3 g, dim3 b, size_t sh = 0, cudaStream_t st = 0);
cudaError_t cudaConfigureCall(dim3 g, dim3 b, size_t sh = 0, cudaStream_t st = 0);
cudaError_t cudaSetupArgument(const void*, size_t, size_t);
cudaError_t cudaLaunch(const void*);
cudaError_t cudaLaunchKernel(const void*, dim3, dim3, void**, size_t, cudaStream_t);
}

template <class T> cudaError_t cudaMalloc(T** p, size_t n) { return cudaMalloc((void**)p, n); }
template <class T> cudaError_t cudaMallocAsync(T** p, size_t n, cudaStream_t s) { return cudaMallocAsync((void**)p, n, s); }
__device__ unsigned long long atomicAdd(unsigned long long*, unsigned long long);
__device__ unsigned long long __brevll(unsigned long long);
__device__ unsigned __brev(unsigned);
__device__ int __popcll(unsigned long long);
__device__ int __ffsll(long long);
__device__ unsigned __shfl_down_sync(unsigned, unsigned, unsigned, int = 32);
// Milestone M38 (R's rows by int8 products): four products of signed bytes added to c, and a word of two words' bytes.
__device__ int __dp4a(int, int, int);
__device__ unsigned __byte_perm(unsigned, unsigned, unsigned);
__device__ unsigned long long __shfl_down_sync(unsigned, unsigned long long, unsigned, int = 32);
__device__ unsigned long long atomicAdd(unsigned long long*, unsigned long long);
__device__ unsigned atomicAdd(unsigned*, unsigned);
