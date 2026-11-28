//! The guest of the integer Gemma 3 (`crates/guest-gemma3`, milestone M10): its program as built,
//! its runs on the synthetic models of `tests/fixtures/gemma3-synth-*` in both modes against the
//! native forward pass, and the tamper cases of milestone M4 on them, each refused for its
//! reason. The same tests for the guest of the integer GPT-2 are `program.rs`, `guest.rs` and
//! `tamper.rs`; the harness is the one they use.
//!
//! What is under test at milestone M10 is that a second architecture is a second program and
//! nothing else: the checks of `crates/check`, SP1 and the verifier's code are those of the
//! first. So two tests here are about the first program: it is still the recorded one, and the
//! second verifier is the first one's sources with another program file.
//!
//! No security claim: a tamper test that passes shows that the change it makes is refused, and
//! nothing about changes that were not tried. Nothing is proved here; this is SP1's local
//! executor.

use std::path::{Path, PathBuf};

use intgpt2_claim::{Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::tamper::{sample, Base, Expect, Layout, Reason, Sizes, SplitMix64, SWEEP_SEED, TWISTS};
use intgpt2_host::{commitment, AnyModel, Arch};
use intgpt2_sp1::digest::{self, synthetic_requests, GEMMA3_SYNTH};
use intgpt2_sp1::prove::{program_file, program_of, recorded, GEMMA3_PROGRAM_FILE};
use intgpt2_sp1::tamper::{case_line, describe, run_case, stop_faults};
use intgpt2_sp1::*;
use intgpt2_verifier::program::{Program, PROGRAM_FILE};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/sp1 has a repository root above it")
        .to_path_buf()
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// The weights file of a synthetic model and the requests of the tests on it, as claims.
fn fixture(name: &str, mode: u32) -> (Vec<u8>, Vec<(String, Claim)>) {
    let (data, requests) = synthetic_requests(&repository_root().join("tests/fixtures"), name).unwrap();
    let claims = requests
        .into_iter()
        .map(|(ident, prompt, reply)| {
            let claim = Claim {
                mode,
                commitment: commitment(&data),
                semantics: Arch::Gemma3.semantics_id().as_bytes().to_vec(),
                prompt,
                reply,
            };
            (ident, claim)
        })
        .collect();
    (data, claims)
}

// ---------------------------------------------------------------------------------------------
// The two programs
// ---------------------------------------------------------------------------------------------

#[test]
fn the_program_of_the_integer_gpt2_is_still_the_recorded_one() {
    // The claim under test: a second architecture leaves the first program alone. Size and
    // SHA-256 of the file against crates/verifier/program.txt; `program.rs` compares the key.
    let elf: &[u8] = &GUEST_ELF;
    let gpt2 = Program::recorded();
    assert_eq!(
        program_line(),
        format!("PROGRAM bytes={} sha256={}", gpt2.elf_bytes, gpt2.elf_sha256),
        "the guest program of the integer GPT-2 is no longer the file of crates/verifier/program.txt"
    );
    assert_eq!(elf.len() as u64, gpt2.elf_bytes);
    assert_eq!(recorded(Arch::Gpt2), gpt2);
    assert_eq!(program_line_of(Arch::Gpt2), program_line());
}

#[test]
fn the_second_program_is_another_program_with_its_own_file() {
    let (first, second): (&[u8], &[u8]) = (&GUEST_ELF, &GEMMA3_GUEST_ELF);
    assert!(first != second);
    let gemma3 = recorded(Arch::Gemma3);
    assert_eq!(gemma3.format(), GEMMA3_PROGRAM_FILE);
    assert_ne!(gemma3.vkey, Program::recorded().vkey);
    assert_ne!(GEMMA3_PROGRAM_FILE, PROGRAM_FILE);
    assert_eq!(
        program_line_of(Arch::Gemma3),
        format!("PROGRAM bytes={} sha256={}", gemma3.elf_bytes, gemma3.elf_sha256),
        "{} is not about the guest of this checkout",
        program_file(Arch::Gemma3)
    );
    // The tracked file is the one this crate was built with.
    let tracked = std::fs::read_to_string(repository_root().join(program_file(Arch::Gemma3))).unwrap();
    assert_eq!(tracked, GEMMA3_PROGRAM_FILE);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_program_file_of_the_second_verifier_is_what_this_build_gives() {
    // What `intgpt2-sp1 vkey --arch gemma3` prints.
    let program = program_of(&client().await, Arch::Gemma3).await.unwrap();
    assert_eq!(
        program.format(),
        GEMMA3_PROGRAM_FILE,
        "crates/verifier-gemma3/program.txt is not about the guest of this checkout: \
         `intgpt2-sp1 vkey --arch gemma3 > crates/verifier-gemma3/program.txt`"
    );
}

#[test]
fn the_second_verifier_is_the_first_one_with_another_program_file() {
    // Every source file and every test of crates/verifier-gemma3 is a symbolic link to the file of
    // the same name in crates/verifier, and none is missing: the code of the two cannot differ.
    let root = repository_root();
    for folder in ["src", "tests", "tests/common"] {
        let (first, second) = (
            root.join("crates/verifier").join(folder),
            root.join("crates/verifier-gemma3").join(folder),
        );
        let mut names: Vec<String> = std::fs::read_dir(&first)
            .unwrap()
            .map(|e| e.unwrap())
            .filter(|e| e.file_type().unwrap().is_file())
            .map(|e| e.file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert!(!names.is_empty(), "{folder}");
        let mut linked: Vec<String> = std::fs::read_dir(&second)
            .unwrap()
            .map(|e| e.unwrap())
            .filter(|e| !e.file_type().unwrap().is_dir())
            .map(|e| e.file_name().into_string().unwrap())
            .collect();
        linked.sort();
        assert_eq!(linked, names, "{folder}: the same files");
        let up = "../".repeat(folder.split('/').count() + 1);
        for name in &names {
            let target = std::fs::read_link(second.join(name))
                .unwrap_or_else(|e| panic!("{folder}/{name} is not a symbolic link: {e}"));
            assert_eq!(target, PathBuf::from(format!("{up}verifier/{folder}/{name}")), "{folder}/{name}");
        }
    }
    // What does differ: the program file, and the name of the package.
    let manifest = std::fs::read_to_string(root.join("crates/verifier-gemma3/Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"intgemma3-verifier\""));
    assert!(
        manifest.contains("\nsp1-verifier = \"=6.10.0\"\n"),
        "sp1-verifier at the release of the prover, with no feature: `experimental` stays off"
    );
}

#[test]
fn the_second_guest_is_built_like_the_first() {
    let elf: &[u8] = &GEMMA3_GUEST_ELF;
    let root = repository_root();
    // No path of this machine in the program.
    let mut checked = 0;
    let mut folders = vec![root.clone()];
    folders.extend(root.canonicalize());
    for name in ["HOME", "CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(value) = std::env::var_os(name) {
            folders.push(PathBuf::from(&value));
            folders.extend(PathBuf::from(value).canonicalize());
        }
    }
    for folder in folders {
        let text = folder.to_string_lossy().into_owned();
        if text.len() < 4 {
            continue;
        }
        assert!(!contains(elf, text.as_bytes()), "the program holds the folder {text}");
        checked += 1;
    }
    assert!(checked >= 2);
    // Its sources by their place in the guest's workspace, the registry under its fixed name.
    for name in [
        &b"gemma3/src/forward.rs"[..],
        &b"check/src/checked.rs"[..],
        &b"cargo-home/registry/src/"[..],
    ] {
        assert!(contains(elf, name), "no string {}", String::from_utf8_lossy(name));
    }
    assert!(!contains(elf, b"zkvm-inference/"));
    // The links, and the package keys of the top-level workspace.
    let guest = root.join("crates/guest-gemma3");
    for name in ["model", "gemma3", "claim", "check"] {
        let target = std::fs::read_link(guest.join(name))
            .unwrap_or_else(|e| panic!("crates/guest-gemma3/{name} is not a symbolic link: {e}"));
        assert_eq!(target, Path::new("..").join(name), "{name}");
    }
    let keys = |manifest: PathBuf| {
        let text = std::fs::read_to_string(&manifest).unwrap();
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
    };
    assert_eq!(keys(guest.join("Cargo.toml")), keys(root.join("Cargo.toml")));
    // The registry crates at the versions the first guest pins: the two lockfiles differ only in
    // the packages of this repository.
    let third_party = |lock: PathBuf| {
        let text = std::fs::read_to_string(lock).unwrap();
        let mut out = Vec::new();
        for block in text.split("\n[[package]]\n").skip(1) {
            if block.contains("\nsource = ") {
                let mut lines = block.lines();
                out.push(format!("{} {}", lines.next().unwrap(), lines.next().unwrap()));
            }
        }
        out.sort();
        out
    };
    let (first, second) = (
        third_party(root.join("crates/guest/Cargo.lock")),
        third_party(guest.join("Cargo.lock")),
    );
    assert!(first.len() > 20);
    assert_eq!(first, second);
}

// ---------------------------------------------------------------------------------------------
// The guest against the native forward pass
// ---------------------------------------------------------------------------------------------

#[test]
fn the_inputs_say_which_program_runs() {
    let (gemma3, claims) = fixture("gemma3-synth-a", MODE_PLAIN);
    let claim = claims[0].1.encode();
    let gpt2 = std::fs::read(repository_root().join("tests/fixtures/synth-a.bin")).unwrap();
    assert_eq!(arch_of(&claim, &gemma3), Arch::Gemma3);
    assert_eq!(arch_of(&claim, &gpt2), Arch::Gpt2, "the weights file decides");
    // A weights file whose magic was changed: the program its claim names.
    let mut changed = gemma3.clone();
    changed[0] ^= 1;
    assert_eq!(arch_of(&claim, &changed), Arch::Gemma3);
    // Nothing names an architecture: the first program, as before there were two.
    assert_eq!(arch_of(b"no claim", &changed), Arch::Gpt2);
    assert_eq!(arch_of(b"no claim", b""), Arch::Gpt2);
}

#[tokio::test(flavor = "multi_thread")]
async fn both_modes_equal_the_native_forward_pass_on_the_synthetic_models() {
    let client = client().await;
    let mut runs = 0;
    for name in GEMMA3_SYNTH {
        let (data, claims) = fixture(name, MODE_PLAIN);
        let model = AnyModel::new(&data).unwrap();
        assert_eq!(model.arch(), Arch::Gemma3);
        for (ident, plain) in claims {
            let reference = native(&plain, &data).unwrap();
            assert!(reference.accepts(&plain.reply), "{name} {ident}");
            let run = execute(&client, &plain, &data, true).await;
            check(&run, &plain, &reference).unwrap_or_else(|e| panic!("{name} {ident} plain: {e}"));
            assert_eq!(run.exit_code(), Some(0));

            let checked = Claim {
                mode: MODE_CHECKED,
                ..plain.clone()
            };
            let hinted = hints(&checked, &data).unwrap();
            // The number of hints is the one the order of SPEC-0004 gives, and the one the check counts.
            let (p, r) = (checked.prompt.len(), checked.reply.len());
            assert_eq!(hinted.len(), Layout::of(&Sizes::of(&model), p, r).len, "{name} {ident}");
            assert_eq!(Some(hinted.len()), intgpt2_check::hint_len_of(model.shape(), p, r));
            let run = execute_checked(&client, &checked, &data, &hinted, true).await;
            check(&run, &checked, &reference).unwrap_or_else(|e| panic!("{name} {ident} checked: {e}"));
            assert_eq!(run.exit_code(), Some(0));
            // The digest of the hints that the guest made with SP1's precompile is the native one.
            assert_eq!(
                digest::guest_hints_digest(&run.stderr),
                Some(digest::digest(&hinted)),
                "{name} {ident}"
            );
            // Mode checked computes no product: its regions of the products hold the checks.
            let regions = run.regions();
            assert!(regions.contains_key("weight-pass-7-head") && regions.contains_key("take-2-scores"));
            runs += 2;
        }
    }
    assert_eq!(runs, 24);
}

#[tokio::test(flavor = "multi_thread")]
async fn each_guest_refuses_the_claims_and_files_of_the_other() {
    let client = client().await;
    let (gemma3, claims) = fixture("gemma3-synth-a", MODE_PLAIN);
    let claim = claims[0].1.clone();
    let refused = |run: &Run, message: &str| {
        assert_eq!(run.exit_code(), Some(1), "{}", describe(run));
        assert!(run.committed().is_empty());
        let panic = run.panic().expect("a panic");
        assert!(panic.message.starts_with(message), "{}", panic.message);
        assert_eq!(panic.file, "src/main.rs");
    };
    // The guest of the integer Gemma 3 with a claim that names the semantics of the integer GPT-2.
    let other = Claim {
        semantics: Arch::Gpt2.semantics_id().as_bytes().to_vec(),
        ..claim.clone()
    };
    assert_eq!(arch_of(&other.encode(), &gemma3), Arch::Gemma3);
    let run = execute(&client, &other, &gemma3, true).await;
    refused(&run, "the claim names a semantics identifier this program does not implement");
    // The guest of the integer GPT-2 with a weights file of its own and a claim of the other
    // semantics.
    let gpt2 = std::fs::read(repository_root().join("tests/fixtures/synth-a.bin")).unwrap();
    let other = Claim {
        commitment: commitment(&gpt2),
        ..claim.clone()
    };
    let run = execute(&client, &other, &gpt2, true).await;
    refused(&run, "the claim names a semantics identifier this program does not implement");
    // A wrong reply token, and a changed weight byte.
    let mut wrong = claim.clone();
    let vocab = AnyModel::new(&gemma3).unwrap().vocab() as u32;
    wrong.reply[1] = (wrong.reply[1] + 1) % vocab;
    let run = execute(&client, &wrong, &gemma3, true).await;
    refused(&run, "a reply token is not the top token of the logits before it");
    let mut changed = gemma3.clone();
    let middle = changed.len() / 2;
    changed[middle] ^= 4;
    let run = execute(&client, &claim, &changed, true).await;
    refused(&run, "the SHA-256 of the weights file is not the model commitment");
}

// ---------------------------------------------------------------------------------------------
// Tamper cases
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn every_tamper_case_ends_as_expected_on_the_synthetic_models() {
    let client = client().await;
    for name in GEMMA3_SYNTH {
        let (data, claims) = fixture(name, MODE_CHECKED);
        let base = Base::new(&data, &claims[0].1, digest::guest()).unwrap();
        let cases = base.cases().unwrap();
        assert_eq!(cases.len(), 29, "{name}");
        let (mut stopped, mut accepted) = (0, 0);
        for (i, case) in cases.iter().enumerate() {
            let outcome = run_case(&client, &base, case).await;
            assert!(outcome.pass, "{name}: {}", case_line(i + 1, case, &outcome));
            match case.expect {
                Expect::Stop(_) => stopped += 1,
                Expect::Accept => accepted += 1,
            }
        }
        // The control and the claim about another model are accepted; so is a changed prompt if
        // the model gives it the same reply, which then is a true claim.
        assert!(matches!((stopped, accepted), (27, 2) | (26, 3)), "{name}: {stopped} + {accepted}");
        // Among the refused: each kind of product, by the check of its place.
        let mut kinds = std::collections::BTreeSet::new();
        for case in &cases {
            if let Expect::Stop(Reason::Hints(intgpt2_check::Failure::Check { request: 0, kind, .. })) = &case.expect {
                kinds.insert(format!("{kind:?}"));
            }
        }
        assert_eq!(kinds.len(), 7, "{name}: {kinds:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_seeded_sample_of_changed_hints_stops_the_guest_at_the_check_of_its_place() {
    // As `tamper.rs` does for the first guest: 48 hinted values per model, chosen from the seed,
    // each changed in one of the four ways in turn. The place of a value, worked out from the
    // order of the hints in SPEC-0004, section 7.3, says which check must fail.
    const PER_MODEL: usize = 48;
    let client = client().await;
    for (m, name) in GEMMA3_SYNTH.into_iter().enumerate() {
        let (data, claims) = fixture(name, MODE_CHECKED);
        let base = Base::new(&data, &claims[0].1, digest::guest()).unwrap();
        let mut rng = SplitMix64(SWEEP_SEED + 100 + m as u64);
        let indices = sample(base.hints.len(), PER_MODEL, &mut rng);
        let mut kinds = std::collections::BTreeSet::new();
        for (n, index) in indices.into_iter().enumerate() {
            let twist = TWISTS[n % TWISTS.len()];
            let place = base.layout.place(index);
            let mut hints = base.hints.clone();
            hints[index] = twist.apply(hints[index], &mut rng);
            let run = execute_checked(&client, &base.claim, &data, &hints, true).await;
            let faults = stop_faults(&run, &Reason::Hints(place.failure()));
            assert!(
                faults.is_empty(),
                "{name}: hint {index} ({place}) {}: {faults:?}; {}",
                twist.name(),
                describe(&run)
            );
            kinds.insert(format!("{:?}", place.kind));
        }
        assert!(kinds.len() >= 6, "{name}: {kinds:?}");
    }
}
