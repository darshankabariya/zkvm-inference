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
//! **No security claim.** A case that passes shows that this change was refused. Nothing is
//! proved here, and nothing is shown about changes that were not tried.

use std::time::Duration;

use intgpt2_host::tamper::{native as native_steps, Base, Case, Expect, Reason};
use sp1_sdk::LightProver;

use crate::{check, execute_raw_checked, native as native_reference, Run};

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

/// What a run of the guest looks like from the host, in one line.
pub fn describe(run: &Run) -> String {
    let code = match run.exit_code() {
        Some(code) => format!("exit code {code}"),
        None => "exit code not reported".to_string(),
    };
    let values = format!("{} bytes of public values", run.committed().len());
    match run.panic() {
        Some(p) => format!("{code}, {values}, panic at {}: {}", p.location, p.message),
        None if run.stderr.trim().is_empty() => format!("{code}, {values}, no panic"),
        None => format!(
            "{code}, {values}, standard error: {}",
            run.stderr.trim().replace('\n', " / ")
        ),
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
            if panic.file != reason.guest_file() {
                faults.push(format!(
                    "the panic is raised in {}, expected {}",
                    panic.file,
                    reason.guest_file()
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
    let native = native_steps(&inputs.weights, &inputs.claim, &inputs.hint_bytes);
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
        inputs.hint_bytes,
        true,
    )
    .await;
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
