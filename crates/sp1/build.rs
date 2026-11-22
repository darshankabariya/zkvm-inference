// Compiles ../guest for riscv64im-succinct-zkvm-elf with the Succinct Rust toolchain and exports
// SP1_ELF_intgpt2-guest, which `include_elf!` reads. `locked`: the guest is built with exactly
// the dependency versions of its tracked Cargo.lock.
//
// `rustflags`: the compiler writes the names of source files into the program, for the messages
// of its panics, and by default as absolute paths. The program then differs from one checkout to
// the next: the strings have another length, the code after them lies at other addresses, and
// SP1's prover gas, which depends on those addresses, came out one unit apart for the same
// request (research/evidence/sp1-findings.md, section H10). `--remap-path-prefix` has the
// compiler write two folders under fixed names instead: the repository root as `zkvm-inference`
// and cargo's home, where the sources of the registry crates lie, as `cargo-home`. sp1-build
// appends these flags to its own (`get_rust_compiler_flags`, crates/build/src/command/utils.rs
// at release 6.10.0). `crates/sp1/tests/program.rs` checks the result.
//
// This is not SP1's reproducible build, which compiles in a Docker container (`docker` of
// `BuildArgs`). It removes the two folders of this machine that were found in the program and
// nothing else: whether another machine builds the same program was not tried.
use std::path::{Path, PathBuf};

const ROOT_NAME: &str = "zkvm-inference";
const CARGO_HOME_NAME: &str = "cargo-home";

/// Cargo's home as cargo finds it: `CARGO_HOME`, which rustup sets for the cargo it starts, or
/// `.cargo` in the home directory.
fn cargo_home() -> Option<PathBuf> {
    match std::env::var_os("CARGO_HOME") {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => std::env::var_os("HOME")
            .filter(|home| !home.is_empty())
            .map(|home| PathBuf::from(home).join(".cargo")),
    }
}

/// One flag for the folder as it is written and one with its symbolic links resolved, if that is
/// another path: sp1-build starts the guest's build in the resolved folder of the guest.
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
    // crates/sp1 lies two folders below the repository root.
    let manifest_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let root = manifest_dir
        .ancestors()
        .nth(2)
        .expect("crates/sp1 has a repository root above it");
    remap(&mut rustflags, root, ROOT_NAME);
    if let Some(home) = cargo_home() {
        remap(&mut rustflags, &home, CARGO_HOME_NAME);
    }
    let args = sp1_build::BuildArgs {
        locked: true,
        rustflags,
        ..Default::default()
    };
    sp1_build::build_program_with_args("../guest", args);
}
