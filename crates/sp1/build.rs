// Compiles ../guest for riscv64im-succinct-zkvm-elf with the Succinct Rust toolchain and exports
// SP1_ELF_intgpt2-guest, which `include_elf!` reads. `locked`: the guest is built with exactly
// the dependency versions of its tracked Cargo.lock. Since milestone M10 it compiles a second
// guest the same way, ../guest-gemma3 (SP1_ELF_intgemma3-guest), the program of the integer
// Gemma 3; nothing below differs between the two but the feature of milestone M7, which only the
// first guest has, and the variable that names the features of each (milestone M13).
//
// `rustflags`: the compiler writes the names of source files into the program, for the messages
// of its panics, and where it is given an absolute path it writes that. The program then differs
// from one checkout to the next: the strings have another length, the code after them lies at
// other addresses, and SP1's prover gas, which depends on those addresses, came out one unit
// apart for the same request (research/evidence/sp1-findings.md, section H10).
// `--remap-path-prefix` has the compiler write two folders under fixed names instead: cargo's
// home, where the sources of the registry crates lie, as `cargo-home`, and the repository root
// as `zkvm-inference`. sp1-build appends these flags to its own (`get_rust_compiler_flags`,
// crates/build/src/command/utils.rs at release 6.10.0).
//
// The second flag is a guard. The crates of this repository that the guest uses lie inside the
// guest's workspace, through the links in ../guest (see ../guest/Cargo.toml for why), so cargo
// gives their files to the compiler by relative paths and no path under the repository root
// reaches the program today. `tests/program.rs` checks the result: no path of this machine in
// the program.
//
// This is not SP1's reproducible build, which compiles in a Docker container (`docker` of
// `BuildArgs`). It takes out of the program what was found to depend on the folder of the
// checkout and on the home directory: whether another machine builds the same program was not
// tried.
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
    // Features of the guest: none for the recorded program. Milestone M7 measures a variant of the
    // guest with the feature `hints-keccak` (../guest/Cargo.toml): set INTGPT2_GUEST_FEATURES to
    // build it, best into a target folder of its own. The value reaches the host's code as the
    // variable of the same name (`intgpt2_sp1::digest::guest`).
    println!("cargo:rerun-if-env-changed=INTGPT2_GUEST_FEATURES");
    let features = std::env::var("INTGPT2_GUEST_FEATURES").unwrap_or_default();
    println!("cargo:rustc-env=INTGPT2_GUEST_FEATURES={features}");
    let args = sp1_build::BuildArgs {
        locked: true,
        rustflags: rustflags.clone(),
        features: features
            .split(',')
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect(),
        ..Default::default()
    };
    sp1_build::build_program_with_args("../guest", args);
    // The guest of the integer Gemma 3: the same flags. Features: none for the recorded program;
    // milestone M13 measures variants of both guests (`sums-uint256`, ../guest-gemma3/Cargo.toml),
    // which INTGEMMA3_GUEST_FEATURES names as INTGPT2_GUEST_FEATURES names those of the first.
    println!("cargo:rerun-if-env-changed=INTGEMMA3_GUEST_FEATURES");
    let gpt2_features = features;
    let features = std::env::var("INTGEMMA3_GUEST_FEATURES").unwrap_or_default();
    println!("cargo:rustc-env=INTGEMMA3_GUEST_FEATURES={features}");
    // The tamper cases of this build expect a failed check to be raised in the file of the check
    // that both guests run (`intgpt2_sp1::tamper::check_file`), so the two get the variant of M13
    // together or not at all.
    let variant = |f: &str| f.split(',').any(|f| f.starts_with("sums-uint256"));
    assert!(
        variant(&gpt2_features) == variant(&features),
        "INTGPT2_GUEST_FEATURES and INTGEMMA3_GUEST_FEATURES must both name sums-uint256 or neither"
    );
    let args = sp1_build::BuildArgs {
        locked: true,
        rustflags,
        features: features
            .split(',')
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect(),
        ..Default::default()
    };
    sp1_build::build_program_with_args("../guest-gemma3", args);
}
