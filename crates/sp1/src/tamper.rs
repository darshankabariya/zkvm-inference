//! Tamper tests (milestone M4), the guest's side: runs the cases of `intgpt2_host::tamper`
//! through the guest in SP1's local executor and requires each to end as the case says.
//!
//! A case that must be refused passes only if all of this holds:
//!
//! 1. the native run of the guest's steps (`intgpt2_host::tamper::native`) refuses it for the
//!    expected reason;
//! 2. the guest ends with exit code 1, the code of a panic;
//! 3. the guest commits no public values;
//! 4. the panic is raised in the expected source file of the guest and carries the expected
//!    message, word for word: for a failed check that names the product, the block, the head and
//!    the position.
//!
//! So a guest that stops for another reason than the expected one does not pass, and neither
//! does one that crashes. A case that must be accepted passes only if the guest ends with exit
//! code 0 and commits the claim it was given and the digest of the logits that the native forward
//! pass computes.
//!
//! Every run is made with SP1's gas estimation on, because the executor reports an exit code only
//! then ([`crate::Run::exit_code`]).
//!
//! Since milestone M7 the guest writes the digest of the hints on its standard error once it has
//! computed it with SP1's precompile; where it did, that digest must also be the one computed
//! natively for the same hints ([`crate::digest`]), or the case does not pass.
//!
//! **No security claim.** A case that passes shows that this change was refused. Nothing is
//! proved here, and nothing is shown about changes that were not tried.

use std::time::Duration;

use intgpt2_check::hints_from_bytes;
use intgpt2_host::hex;
use intgpt2_claim::Batch;
use intgpt2_host::tamper::{
    native as native_steps, native_batch, Base, BatchBase, BatchCase, Case, Expect, Reason,
};
use sp1_sdk::LightProver;

use crate::digest::guest_hints_digest;
use crate::{check, check_batch, execute_raw_checked, native as native_reference, Run};

/// How one case ended.
pub struct Outcome {
    pub pass: bool,
    /// What the native run found, in words.
    pub native: String,
    /// What the guest did, in words: exit code, public values, panic.
    pub guest: String,
    /// What did not match, if anything.
    pub faults: Vec<String>,
    /// Instructions the guest executed before it ended.
    pub cycles: u64,
    /// SP1's prover gas for the run.
    pub gas: u64,
    pub wall: Duration,
}

/// What a run of the guest looks like from the host, in one line. The line with the digest of the
/// hints, which every run in mode checked writes once it has hashed them, is left out of it.
pub fn describe(run: &Run) -> String {
    let code = match run.exit_code() {
        Some(code) => format!("exit code {code}"),
        None => "exit code not reported".to_string(),
    };
    let values = format!("{} bytes of public values", run.committed().len());
    let other: Vec<&str> = run
        .stderr
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("hints digest "))
        .collect();
    match run.panic() {
        Some(p) => format!("{code}, {values}, panic at {}: {}", p.location, p.message),
        None if other.is_empty() => format!("{code}, {values}, no panic"),
        None => format!("{code}, {values}, standard error: {}", other.join(" / ")),
    }
}

/// If the guest wrote the digest of the hints, whether it is the one computed natively for the same
/// bytes. `None` if it wrote none, which is what a guest that stops before it hashes the hints does.
pub fn digest_fault(run: &Run, base: &Base<'_>, hint_bytes: &[u8]) -> Option<String> {
    let guest = guest_hints_digest(&run.stderr)?;
    let native = hints_from_bytes(hint_bytes).map(|hints| base.digest.digest(&hints));
    match native {
        Some(native) if native == guest => None,
        Some(native) => Some(format!(
            "the guest's digest of the hints is {}, the native one {}",
            hex(&guest),
            hex(&native)
        )),
        None => Some("the guest hashed hints that are not a whole number of values".to_string()),
    }
}

/// The file of the guest in which the panic of a reason is raised, for the guests of this build:
/// [`Reason::guest_file`], except that the variant of milestone M13 (both guests built with the
/// feature `sums-uint256`, `build.rs`) raises a failed check in `check/src/wide.rs`, its copy of
/// the check, where the recorded programs raise it in `check/src/checked.rs`. The message is the
/// same word for word.
pub fn check_file(file: &'static str) -> &'static str {
    let variant = crate::digest::GUEST_FEATURES
        .split(',')
        .any(|f| f.starts_with("sums-uint256"));
    if variant && file == "check/src/checked.rs" {
        "check/src/wide.rs"
    } else {
        file
    }
}

/// What must hold of a run of the guest that is to stop for `reason`. Returns what does not.
pub fn stop_faults(run: &Run, reason: &Reason) -> Vec<String> {
    let mut faults = Vec::new();
    if run.exit_code() != Some(1) {
        faults.push(format!(
            "exit code {:?}, expected 1 (a panic)",
            run.exit_code()
        ));
    }
    if !run.committed().is_empty() {
        faults.push(format!(
            "{} bytes of public values, expected none",
            run.committed().len()
        ));
    }
    match (run.panic(), reason.guest_message()) {
        (Some(panic), Some(message)) => {
            if panic.message != message {
                faults.push(format!(
                    "the panic says {:?}, expected {message:?}",
                    panic.message
                ));
            }
            let file = check_file(reason.guest_file());
            if panic.file != file {
                faults.push(format!(
                    "the panic is raised in {}, expected {file}",
                    panic.file
                ));
            }
        }
        (None, _) => faults.push("no panic on the guest's standard error".to_string()),
        (_, None) => faults.push(format!("no guest message is known for: {reason}")),
    }
    faults
}

/// Runs one case natively and through the guest.
pub async fn run_case(client: &LightProver, base: &Base<'_>, case: &Case) -> Outcome {
    let inputs = base
        .inputs(&case.change)
        .unwrap_or_else(|e| panic!("{}: {e}", case.name));
    let native = native_steps(
        &inputs.weights,
        &inputs.claim,
        &inputs.hint_bytes,
        base.digest,
    );
    let mut faults = Vec::new();
    let native_words = match (&case.expect, &native) {
        (Expect::Accept, Ok(_)) => "accepted".to_string(),
        (Expect::Stop(want), Err(found)) => {
            if want != found {
                faults.push("the native run stops for another reason".to_string());
            }
            found.to_string()
        }
        (Expect::Stop(_), Ok(_)) => {
            faults.push("the native run accepts".to_string());
            "accepted".to_string()
        }
        (Expect::Accept, Err(found)) => {
            faults.push("the native run stops".to_string());
            found.to_string()
        }
    };

    let run = execute_raw_checked(
        client,
        &inputs.claim.encode(),
        &inputs.weights,
        inputs.hint_bytes.clone(),
        true,
    )
    .await;
    faults.extend(digest_fault(&run, base, &inputs.hint_bytes));
    match &case.expect {
        Expect::Stop(reason) => faults.extend(stop_faults(&run, reason)),
        Expect::Accept => {
            if run.exit_code() != Some(0) {
                faults.push(format!("exit code {:?}, expected 0", run.exit_code()));
            }
            // The committed claim is the claim given, changed commitment included, and the digest
            // is the one of the native forward pass that computes its products itself.
            match native_reference(&inputs.claim, &inputs.weights) {
                Ok(reference) => {
                    if let Err(e) = check(&run, &inputs.claim, &reference) {
                        faults.push(e);
                    }
                    if let Ok(found) = &native {
                        if found.logits_digest != reference.logits_digest {
                            faults.push(
                                "the native run with hinted products has other logits".to_string(),
                            );
                        }
                    }
                }
                Err(e) => faults.push(format!("native reference: {e}")),
            }
        }
    }
    Outcome {
        pass: faults.is_empty(),
        native: native_words,
        guest: describe(&run),
        faults,
        cycles: run.cycles(),
        gas: run.gas().unwrap_or(0),
        wall: run.wall,
    }
}

/// The line `intgpt2-sp1 tamper` prints about a case: its number and name, the change, the
/// expected reason, the reason the native run found and what the guest did, pass or FAIL. The
/// cycles are those the guest executed before it ended; they do not depend on the machine.
pub fn case_line(number: usize, case: &Case, outcome: &Outcome) -> String {
    let mut line = format!(
        "CASE {number:02} {} {} | change: {} | expected: {} | native: {} | guest: {} | cycles={} gas={} wall_s={:.1}",
        if outcome.pass { "pass" } else { "FAIL" },
        case.name,
        case.what,
        case.expect,
        outcome.native,
        outcome.guest,
        outcome.cycles,
        outcome.gas,
        outcome.wall.as_secs_f64()
    );
    for fault in &outcome.faults {
        line.push_str(&format!(" | FAULT: {fault}"));
    }
    line
}

/// Runs one tamper case of a batch (milestone M12) natively and in the guest, with gas
/// estimation on, as [`run_case`] does for a case of one request.
pub async fn run_batch_case(client: &LightProver, base: &BatchBase<'_>, case: &BatchCase) -> Outcome {
    let native = native_batch(base.weights, &case.claim_bytes, &case.hint_bytes, base.digest);
    let mut faults = Vec::new();
    let native_words = match (&case.expect, &native) {
        (Expect::Accept, Ok(_)) => "accepted".to_string(),
        (Expect::Stop(want), Err(found)) => {
            if want != found {
                faults.push("the native run stops for another reason".to_string());
            }
            found.to_string()
        }
        (Expect::Stop(_), Ok(_)) => {
            faults.push("the native run accepts".to_string());
            "accepted".to_string()
        }
        (Expect::Accept, Err(found)) => {
            faults.push("the native run stops".to_string());
            found.to_string()
        }
    };
    let run = execute_raw_checked(
        client,
        &case.claim_bytes,
        base.weights,
        case.hint_bytes.clone(),
        true,
    )
    .await;
    // The guest hashes the hints only after it has read a claim; when it did, its digest of them
    // must be the native one.
    if let Some(guest) = guest_hints_digest(&run.stderr) {
        match hints_from_bytes(&case.hint_bytes).map(|hints| base.digest.digest(&hints)) {
            Some(native) if native == guest => {}
            _ => faults.push("the guest's digest of the hints is not the native one".to_string()),
        }
    }
    match &case.expect {
        Expect::Stop(reason) => faults.extend(stop_faults(&run, reason)),
        Expect::Accept => {
            if run.exit_code() != Some(0) {
                faults.push(format!("exit code {:?}, expected 0", run.exit_code()));
            }
            // The committed claim is the batch given, and each digest is the one of the native
            // forward pass that computes its products itself.
            match Batch::decode(&case.claim_bytes) {
                Ok(batch) => {
                    let natives: Result<Vec<_>, String> = batch
                        .claims()
                        .iter()
                        .map(|claim| native_reference(claim, base.weights))
                        .collect();
                    match natives {
                        Ok(natives) => {
                            if let Err(e) = check_batch(&run, &batch, &natives) {
                                faults.push(e);
                            }
                            if let Ok(found) = &native {
                                let same = found
                                    .logits_digests
                                    .iter()
                                    .zip(&natives)
                                    .all(|(a, b)| *a == b.logits_digest);
                                if !same {
                                    faults.push(
                                        "the native run with hinted products has other logits"
                                            .to_string(),
                                    );
                                }
                            }
                        }
                        Err(e) => faults.push(format!("native reference: {e}")),
                    }
                }
                Err(e) => faults.push(format!("the case's claim is not a batch: {e:?}")),
            }
        }
    }
    Outcome {
        pass: faults.is_empty(),
        native: native_words,
        guest: describe(&run),
        faults,
        cycles: run.cycles(),
        gas: run.gas().unwrap_or(0),
        wall: run.wall,
    }
}

/// The line `intgpt2-sp1 tamper` prints for a case of a batch: the fields of [`case_line`].
pub fn batch_case_line(number: usize, case: &BatchCase, outcome: &Outcome) -> String {
    let mut line = format!(
        "CASE {number:02} {} {} | change: {} | expected: {} | native: {} | guest: {} | cycles={} gas={} wall_s={:.1}",
        if outcome.pass { "pass" } else { "FAIL" },
        case.name,
        case.what,
        case.expect,
        outcome.native,
        outcome.guest,
        outcome.cycles,
        outcome.gas,
        outcome.wall.as_secs_f64()
    );
    for fault in &outcome.faults {
        line.push_str(&format!(" | FAULT: {fault}"));
    }
    line
}
