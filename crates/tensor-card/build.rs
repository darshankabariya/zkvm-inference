// Builds ffi/host.cpp, the host's build of include/card/ (and the field of crates/tensor-gpu/include/zk/), for the
// tests and for a prover without a card; with the feature `cuda`, cuda/card.cu too, by NVIDIA's compiler (`nvcc`
// on the PATH, or $NVCC), for the card's architecture in $CARD_ARCH (`sm_89` for an L40S, `sm_90` for an H200),
// linked with the CUDA runtime of $CUDA_HOME (default /usr/local/cuda) and, since milestone M39, its cuBLAS (the int8
// products of the witness of Llama 3's form). The card's build runs on a rented machine only.
fn main() {
    println!("cargo:rerun-if-changed=ffi/host.cpp");
    println!("cargo:rerun-if-changed=cuda/card.cu");
    println!("cargo:rerun-if-changed=include/card");
    println!("cargo:rerun-if-changed=../tensor-gpu/include/zk");
    println!("cargo:rerun-if-env-changed=CARD_ARCH");
    println!("cargo:rerun-if-env-changed=CUDA_HOME");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .file("ffi/host.cpp")
        .include("include")
        .include("../tensor-gpu/include")
        .opt_level(3)
        .warnings(true)
        .extra_warnings(true)
        .compile("cardhost");
    if std::env::var_os("CARGO_FEATURE_CUDA").is_some() {
        let arch = std::env::var("CARD_ARCH").expect("the feature cuda needs CARD_ARCH, such as sm_89 or sm_90");
        let home = std::env::var("CUDA_HOME").unwrap_or_else(|_| "/usr/local/cuda".into());
        cc::Build::new()
            .cuda(true)
            .file("cuda/card.cu")
            .include("include")
            .include("../tensor-gpu/include")
            .flag("-std=c++17")
            .flag("-O3")
            .flag(format!("-arch={arch}"))
            .compile("cardcard");
        println!("cargo:rustc-link-search=native={home}/lib64");
        println!("cargo:rustc-link-lib=cudart");
        println!("cargo:rustc-link-lib=cublas");
        println!("cargo:rustc-link-lib=stdc++");
    }
}
