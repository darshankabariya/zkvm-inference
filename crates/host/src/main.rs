//! `intgpt2`: runs the integer GPT-2 of SPEC-0003 natively.
//!
//!   intgpt2 digests --weights W --tokens F [--layers] [--threads N]
//!   intgpt2 greedy  --weights W --tokens F [--new 16] [--threads N]
//!   intgpt2 commit  --weights W
//!   intgpt2 make-request --weights W --tokens F --id ID --prompt P [--new 16] [--threads N]
//!   intgpt2 request --weights W --request R [--threads N]
//!   intgpt2 witness --weights W --request R --out H [--threads N]
//!   intgpt2 check   --weights W --request R --hints H
//!
//! `digests` and `greedy` print what `python -I -m intgpt2.run` prints for the same arguments, so
//! the two outputs can be compared with diff. `make-request` prints a request file: the first P
//! tokens of sequence ID as the prompt and the model's own greedy reply to them. `request` prints
//! the native reference for a request file, which the guest of `crates/guest` must reproduce; it
//! fails if the reply is not the greedy reply. `witness` makes the hints of mode checked for a
//! request, the result of every matrix product in the order of SPEC-0002, section 8, and writes
//! them to H as little-endian int32. `check` runs natively what the guest does with them in mode
//! checked and fails if a check does. The wall time goes to standard error.

use std::process::ExitCode;
use std::time::Instant;

use intgpt2_host::{
    check_hints, checked_report, commitment, digests, format_request_file, greedy_replies, header,
    hex, hints_line, make_request, parse_request_file, parse_token_file, request_report, witness,
    Threaded,
};
use intgpt2_model::{Model, SEMANTICS_ID};

const USAGE: &str = "usage:
  intgpt2 digests --weights FILE --tokens FILE [--layers] [--threads N]
  intgpt2 greedy  --weights FILE --tokens FILE [--new N] [--threads N]
  intgpt2 commit  --weights FILE
  intgpt2 make-request --weights FILE --tokens FILE --id ID --prompt N [--new N] [--threads N]
  intgpt2 request --weights FILE --request FILE [--threads N]
  intgpt2 witness --weights FILE --request FILE --out FILE [--threads N]
  intgpt2 check   --weights FILE --request FILE --hints FILE";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().ok_or(USAGE)?.as_str();
    let (mut weights, mut tokens, mut layers, mut n_new, mut threads) =
        (None, None, false, 16usize, None);
    let (mut request, mut ident, mut n_prompt) = (None, None, None);
    let (mut out_file, mut hints_file) = (None, None);
    let mut it = args[1..].iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or(format!("{name} needs a value\n{USAGE}"))
        };
        let number =
            |name: &str, text: String| text.parse::<usize>().map_err(|e| format!("{name}: {e}"));
        match arg.as_str() {
            "--weights" => weights = Some(value("--weights")?),
            "--tokens" => tokens = Some(value("--tokens")?),
            "--request" => request = Some(value("--request")?),
            "--id" => ident = Some(value("--id")?),
            "--out" => out_file = Some(value("--out")?),
            "--hints" => hints_file = Some(value("--hints")?),
            "--layers" => layers = true,
            "--new" => n_new = number("--new", value("--new")?)?,
            "--prompt" => n_prompt = Some(number("--prompt", value("--prompt")?)?),
            "--threads" => threads = Some(number("--threads", value("--threads")?)?),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let weights = weights.ok_or(USAGE)?;
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    if mode == "commit" {
        println!("{}", hex(&commitment(&data)));
        return Ok(());
    }
    let mut prod = Threaded::new();
    if let Some(n) = threads {
        prod.threads = n;
    }
    let start = Instant::now();
    if mode == "request" {
        let request = request.ok_or(USAGE)?;
        let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
        let claim = parse_request_file(&text)?;
        let (out, reference) = request_report(&data, &claim, &mut prod)?;
        print!("{out}");
        eprintln!(
            "intgpt2 request: {} positions, {} threads, {:.2} s (weights file read before the clock started)",
            claim.prompt.len() + claim.reply.len(),
            prod.threads,
            start.elapsed().as_secs_f64()
        );
        if !reference.accepts(&claim.reply) {
            return Err(
                "the reply is not the greedy reply of this model to the prompt".to_string(),
            );
        }
        return Ok(());
    }
    if mode == "witness" || mode == "check" {
        let request = request.ok_or(USAGE)?;
        let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
        let claim = parse_request_file(&text)?;
        if claim.commitment != commitment(&data) {
            return Err(
                "the request names another weights file: the commitments differ".to_string(),
            );
        }
        if claim.semantics != SEMANTICS_ID.as_bytes() {
            return Err(format!(
                "the request names another semantics identifier than {SEMANTICS_ID}"
            ));
        }
        let model = Model::new(&data).map_err(|e| format!("weights file: {e:?}"))?;
        print!("{}", header(&data, &model.w.cfg));
        let positions = claim.prompt.len() + claim.reply.len();
        if mode == "witness" {
            let out_file = out_file.ok_or(USAGE)?;
            let w = witness(&data, &claim.prompt, &claim.reply, &mut prod)?;
            let bytes = intgpt2_check::hints_to_bytes(&w.hints);
            std::fs::write(&out_file, &bytes).map_err(|e| format!("{out_file}: {e}"))?;
            println!(
                "request prompt {} reply {} logits {} values {}",
                claim.prompt.len(),
                claim.reply.len(),
                hex(&w.logits_digest),
                claim.reply.len() * model.w.cfg.vocab
            );
            println!("{}", hints_line(&w.hints));
            let greedy = w.top == claim.reply;
            println!(
                "reply is the greedy reply: {}",
                if greedy { "yes" } else { "NO" }
            );
            eprintln!(
                "intgpt2 witness: {positions} positions, {} threads, {:.2} s (weights file read before the clock started; writing {out_file} included)",
                prod.threads,
                start.elapsed().as_secs_f64()
            );
            if !greedy {
                return Err(
                    "the reply is not the greedy reply of this model to the prompt".to_string(),
                );
            }
            return Ok(());
        }
        let hints_file = hints_file.ok_or(USAGE)?;
        let bytes = std::fs::read(&hints_file).map_err(|e| format!("{hints_file}: {e}"))?;
        let hints = intgpt2_check::hints_from_bytes(&bytes).ok_or(format!(
            "{hints_file}: the length is not a multiple of four bytes"
        ))?;
        drop(bytes);
        println!("{}", hints_line(&hints));
        let run = check_hints(&data, &claim, &hints).map_err(|e| format!("REJECTED {e:?}"))?;
        print!("{}", checked_report(&run));
        println!("ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply");
        eprintln!(
            "intgpt2 check: {positions} positions, 1 thread, {:.2} s (weights file read before the clock started; reading {hints_file} included)",
            start.elapsed().as_secs_f64()
        );
        return Ok(());
    }
    let tokens = tokens.ok_or(USAGE)?;
    let text = std::fs::read_to_string(&tokens).map_err(|e| format!("{tokens}: {e}"))?;
    let sequences = parse_token_file(&text)?;
    if mode == "make-request" {
        let (ident, n_prompt) = (ident.ok_or(USAGE)?, n_prompt.ok_or(USAGE)?);
        let (_, ids) = sequences
            .iter()
            .find(|(name, _)| *name == ident)
            .ok_or(format!("{tokens}: no sequence {ident}"))?;
        let claim = make_request(&data, ids, n_prompt, n_new, &mut prod)?;
        let comments = [
            format!(
                "A request: the first {n_prompt} tokens of sequence {ident} of {tokens} as the prompt,"
            ),
            format!(
                "and the greedy reply of {n_new} tokens that the integer model with this commitment"
            ),
            "writes to them. Made by: intgpt2 make-request (crates/host).".to_string(),
        ];
        print!("{}", format_request_file(&comments, &claim));
        return Ok(());
    }
    let out = match mode {
        "digests" => digests(&data, &sequences, layers, &mut prod)?,
        "greedy" => greedy_replies(&data, &sequences, n_new, &mut prod)?,
        _ => return Err(USAGE.to_string()),
    };
    print!("{out}");
    let positions: usize = sequences.iter().map(|(_, ids)| ids.len()).sum();
    eprintln!(
        "intgpt2 {mode}: {} sequences, {positions} prompt positions, {} threads, {:.2} s (weights file read before the clock started)",
        sequences.len(),
        prod.threads,
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
