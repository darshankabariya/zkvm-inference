//! The guest program as built, before anything runs it.
//!
//! The compiler writes the names of source files into a program, for the messages of its panics.
//! By default they are absolute paths, so the program built in one folder is not the program
//! built in another: the strings have another length and the code after them lies at other
//! addresses. SP1's prover gas depends on those addresses (`needs_state_bump`,
//! `crates/core/executor/src/vm.rs` at release 6.10.0: an instruction that runs on into the next
//! 64 KiB of code adds a row), so the same request reported a gas figure that differed by one unit
//! between two checkouts. `build.rs` therefore has the compiler write the repository root and
//! cargo's home under fixed names. These tests hold it to that.
//!
//! The file still differs between two checkouts, in the names of its symbol table, which the
//! executor does not load: `loaded_digest` is the digest to compare, and the last two tests are
//! about it.
//!
//! What they do not show: that the program is the same on another machine, with another
//! operating system or another build of the toolchain. That was not tried.

use std::path::{Path, PathBuf};

use intgpt2_sp1::{loaded_digest, program_line, GUEST_ELF};

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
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
    // crates/sp1 lies two folders below the repository root.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/sp1 has a repository root above it");
    add("the repository root", root.to_path_buf());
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
fn the_guest_program_names_its_sources_by_the_fixed_names() {
    let elf: &[u8] = &GUEST_ELF;
    // A file of this repository that the guest can panic in, and one of a crate from the registry.
    for name in [
        &b"zkvm-inference/crates/model/src/forward.rs"[..],
        &b"zkvm-inference/crates/check/src/checked.rs"[..],
        &b"cargo-home/registry/src/"[..],
    ] {
        assert!(
            contains(elf, name),
            "the guest program does not hold the string {}",
            String::from_utf8_lossy(name)
        );
    }
}

/// Offset in the file of the first byte of the first load segment that holds code or data past
/// the headers: the entry point lies in such a segment. Read from the ELF header and the program
/// headers, as `loaded_digest` reads them.
fn offset_of_entry(elf: &[u8]) -> usize {
    let word = |at: usize| u64::from_le_bytes(elf[at..at + 8].try_into().unwrap());
    let entry = word(24);
    let (headers_at, headers) = (
        word(32) as usize,
        u16::from_le_bytes([elf[56], elf[57]]) as usize,
    );
    for index in 0..headers {
        let at = headers_at + index * 56;
        let kind = u32::from_le_bytes(elf[at..at + 4].try_into().unwrap());
        let (offset, address, size) = (word(at + 8), word(at + 16), word(at + 32));
        if kind == 1 && entry >= address && entry < address + size {
            return (offset + (entry - address)) as usize;
        }
    }
    panic!("the entry point lies in no load segment");
}

#[test]
fn the_digest_of_what_is_loaded_covers_the_code_and_not_the_symbol_table() {
    let elf: Vec<u8> = GUEST_ELF.to_vec();
    let digest = loaded_digest(&elf).unwrap();

    // The first instruction of the program.
    let mut changed = elf.clone();
    changed[offset_of_entry(&elf)] ^= 1;
    assert_ne!(
        loaded_digest(&changed).unwrap(),
        digest,
        "a changed instruction"
    );

    // The entry point itself.
    let mut changed = elf.clone();
    changed[24] ^= 4;
    assert_ne!(
        loaded_digest(&changed).unwrap(),
        digest,
        "another entry point"
    );

    // The end of the file: section names, symbol names and the section headers, none of which
    // the executor loads. The guest keeps its symbol table, which model/guest_loops.py reads.
    let mut changed = elf.clone();
    let tail = changed.len() - 1024;
    for byte in &mut changed[tail..] {
        *byte ^= 0x55;
    }
    assert_eq!(
        loaded_digest(&changed).unwrap(),
        digest,
        "bytes that are not loaded"
    );

    // Not an ELF file, and a file cut off inside its first segment.
    assert!(loaded_digest(b"not an ELF file").is_err());
    assert!(loaded_digest(&elf[..4096]).is_err());
}

#[test]
fn the_program_line_names_the_program_this_crate_runs() {
    let line = program_line().unwrap();
    let elf: &[u8] = &GUEST_ELF;
    assert!(
        line.starts_with(&format!("PROGRAM file_bytes={} file_sha256=", elf.len())),
        "{line}"
    );
    let digest: String = loaded_digest(elf)
        .unwrap()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert!(
        line.ends_with(&format!(" loaded_sha256={digest}")),
        "{line}"
    );
}
