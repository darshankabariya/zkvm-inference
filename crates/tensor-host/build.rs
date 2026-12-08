// Compiles ../tensor-guest (milestone M15), ../tensor-full-guest (milestone M17) and ../tensor-model-guest
// (milestone M18) for riscv64im-succinct-zkvm-elf with the Succinct Rust toolchain and exports
// SP1_ELF_tensor-guest, SP1_ELF_tensor-full-guest and SP1_ELF_tensor-model-guest, which `include_elf!`
// reads. As spike/m14/host/build.rs and crates/sp1/build.rs do: `--remap-path-prefix` has the compiler
// write the repository root as `zkvm-inference` and cargo's home as `cargo-home`, so that the program
// does not depend on the folder of the checkout (SP1's prover gas depends on the addresses of the code:
// research/evidence/sp1-findings.md, section H10); `locked`: the guest is built with exactly the
// versions of its tracked Cargo.lock.
use std::path::{Path, PathBuf};

fn cargo_home() -> Option<PathBuf> {
    match std::env::var_os("CARGO_HOME") {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => std::env::var_os("HOME")
            .filter(|home| !home.is_empty())
            .map(|home| PathBuf::from(home).join(".cargo")),
    }
}

/// One flag for the folder as it is written and one with its symbolic links resolved.
fn remap(flags: &mut Vec<String>, folder: &Path, name: &str) {
    let mut forms = vec![folder.to_path_buf()];
    if let Ok(resolved) = folder.canonicalize() {
        forms.insert(0, resolved);
    }
    for form in forms {
        let flag = format!("--remap-path-prefix={}={name}", form.display());
        if !flags.contains(&flag) {
            flags.push(flag);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_HOME");
    let mut rustflags = Vec::new();
    // crates/tensor-host lies two folders below the repository root.
    let manifest_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let root = manifest_dir.ancestors().nth(2).expect("crates/tensor-host has a repository root above it");
    remap(&mut rustflags, root, "zkvm-inference");
    if let Some(home) = cargo_home() {
        remap(&mut rustflags, &home, "cargo-home");
    }
    let args = sp1_build::BuildArgs {
        locked: true,
        rustflags,
        ..Default::default()
    };
    sp1_build::build_program_with_args("../tensor-guest", args.clone());
    sp1_build::build_program_with_args("../tensor-full-guest", args.clone());
    sp1_build::build_program_with_args("../tensor-model-guest", args);
}
