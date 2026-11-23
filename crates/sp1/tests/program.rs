//! The guest program as built, before anything runs it.
//!
//! Cycle counts and prover gas are figures of one program, and SP1's prover gas depends on the
//! addresses the code lies at (`needs_state_bump`, `crates/core/executor/src/vm.rs` at release
//! 6.10.0: an instruction that runs on into the next 64 KiB of code adds a row). So the program
//! must be the same file wherever the repository is checked out. It was not, in two ways, and
//! the same request reported a gas figure that differed by one unit between two checkouts:
//!
//! - the compiler wrote the absolute paths of source files into the program, for the messages of
//!   its panics, so the strings had another length and the code after them other addresses.
//!   `build.rs` has the compiler write cargo's home and the repository root under fixed names;
//! - cargo handed the compiler, for the three crates of this repository that the guest uses, a
//!   hash that differed from folder to folder, and the compiler wrote it into the names of the
//!   symbols. `../guest/Cargo.toml` reaches the three crates through links inside the guest's
//!   workspace, where the hash does not depend on the folder.
//!
//! Since milestone M5 a last test compares the program with the one that `crates/verifier`
//! accepts proofs of, by SP1's identity of a program, the hash of its verifying key.
//!
//! These tests hold the build to what one checkout can show: no path of this machine in the
//! program, and the sources named the fixed way. That two checkouts give the same file is shown
//! by building in two folders and comparing the line of `intgpt2-sp1 program`; the transcript
//! of the M3 exit test does that (`research/runs/M3-exit-test.md`, sections 2, 5 and 8).
//!
//! What none of it shows: that the program is the same on another machine, with another
//! operating system or another build of the toolchain. That was not tried.

use std::path::{Path, PathBuf};

use intgpt2_sp1::{client, program_line, GUEST_ELF};
use intgpt2_verifier::program::{Program, PROGRAM_FILE};

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// crates/sp1 lies two folders below the repository root.
fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/sp1 has a repository root above it")
        .to_path_buf()
}

/// The folders of this machine that must not be in the program, each as it is written and with
/// its symbolic links resolved.
fn machine_folders() -> Vec<(String, PathBuf)> {
    let mut folders = Vec::new();
    let mut add = |what: &str, path: PathBuf| {
        if let Ok(resolved) = path.canonicalize() {
            folders.push((format!("{what}, links resolved"), resolved));
        }
        folders.push((what.to_string(), path));
    };
    add("the repository root", repository_root());
    for name in ["HOME", "CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(value) = std::env::var_os(name) {
            add(name, PathBuf::from(value));
        }
    }
    folders
}

#[test]
fn the_guest_program_holds_no_path_of_this_machine() {
    let elf: &[u8] = &GUEST_ELF;
    assert!(elf.len() > 1000, "the guest program is {} bytes", elf.len());
    let mut checked = 0;
    for (what, folder) in machine_folders() {
        let text = folder.to_string_lossy().into_owned();
        // A folder as short as "/" says nothing about this machine and is in every path.
        if text.len() < 4 {
            continue;
        }
        assert!(
            !contains(elf, text.as_bytes()),
            "the guest program holds {what} as a string: it would differ from checkout to checkout"
        );
        checked += 1;
    }
    assert!(checked >= 2, "no folder of this machine was looked for");
}

#[test]
fn the_guest_program_names_its_sources_the_fixed_way() {
    let elf: &[u8] = &GUEST_ELF;
    // A file of each crate of this repository that the guest can panic in, by its place in the
    // guest's workspace, and a file of a crate from the registry, under the fixed name of
    // cargo's home.
    for name in [
        &b"model/src/forward.rs"[..],
        &b"check/src/checked.rs"[..],
        &b"cargo-home/registry/src/"[..],
    ] {
        assert!(
            contains(elf, name),
            "the guest program does not hold the string {}",
            String::from_utf8_lossy(name)
        );
    }
    // Reached by `../model`, a crate is given to the compiler by an absolute path, which
    // `build.rs` would write under the name of the repository root. That name in the program
    // means a crate has left the guest's workspace, and the program depends on the folder again.
    assert!(
        !contains(elf, b"zkvm-inference/"),
        "a crate of this repository is not reached through the links of crates/guest"
    );
}

/// The keys under `[workspace.package]` of a manifest, as written.
fn workspace_package(manifest: &Path) -> Vec<String> {
    let text =
        std::fs::read_to_string(manifest).unwrap_or_else(|e| panic!("{}: {e}", manifest.display()));
    let mut keys: Vec<String> = text
        .lines()
        .skip_while(|line| line.trim() != "[workspace.package]")
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect();
    keys.sort();
    keys
}

#[test]
fn the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace() {
    let root = repository_root();
    let top = workspace_package(&root.join("Cargo.toml"));
    let guest = workspace_package(&root.join("crates/guest/Cargo.toml"));
    assert!(
        !top.is_empty(),
        "no [workspace.package] in the top-level Cargo.toml"
    );
    assert_eq!(
        guest, top,
        "crates/model, crates/claim and crates/check must be the same packages in both workspaces"
    );
}

#[test]
fn the_guest_reaches_its_crates_through_links_inside_its_workspace() {
    let guest = repository_root().join("crates/guest");
    for name in ["model", "claim", "check"] {
        let link = guest.join(name);
        let target = std::fs::read_link(&link)
            .unwrap_or_else(|e| panic!("{} is not a symbolic link: {e}", link.display()));
        assert_eq!(target, Path::new("..").join(name), "{name}");
    }
}

#[test]
fn the_program_line_names_the_program_this_crate_runs() {
    let elf: &[u8] = &GUEST_ELF;
    let line = program_line();
    let prefix = format!("PROGRAM bytes={} sha256=", elf.len());
    assert!(line.starts_with(&prefix), "{line}");
    let digest = &line[prefix.len()..];
    assert_eq!(digest.len(), 64, "{line}");
    assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()), "{line}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_program_file_of_the_verifier_is_what_this_build_gives() {
    // What `intgpt2-sp1 vkey` prints: SP1 makes the verifying key of the guest this crate was
    // built with. The tracked file is what `crates/verifier` was built with.
    let program = intgpt2_sp1::prove::program(&client().await).await.unwrap();
    assert_eq!(
        program.format(),
        PROGRAM_FILE,
        "crates/verifier/program.txt is not about the guest of this checkout: the proofs of this \
         guest would be refused. A changed guest needs its runs recorded again (CLAUDE.md), then \
         `intgpt2-sp1 vkey > crates/verifier/program.txt`"
    );
    assert_eq!(program, Program::recorded());
}
