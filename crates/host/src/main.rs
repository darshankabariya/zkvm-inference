//! `intgpt2`: runs the integer GPT-2 of SPEC-0003 natively, and since milestone M10 the integer
//! Gemma 3 of SPEC-0004 as well: every command takes a weights file of either specification, and
//! the magic of the file says which forward pass runs (`intgpt2_host::arch`).
//!
//!   intgpt2 digests --weights W --tokens F [--layers] [--threads N]
//!   intgpt2 greedy  --weights W --tokens F [--new 16] [--threads N]
//!   intgpt2 commit  --weights W
//!   intgpt2 make-request --weights W --tokens F --id ID --prompt P [--new 16] [--threads N]
//!   intgpt2 request --weights W --request R [--threads N]
//!   intgpt2 witness --weights W --request R [--request R]... --out H [--threads N]
//!
//! `digests` and `greedy` print what `python -I -m intgpt2.run` prints for the same arguments, so
//! the two outputs can be compared with diff. `make-request` prints a request file: the first P
//! tokens of sequence ID as the prompt and the model's own greedy reply to them. `request` prints
//! the native reference for a request file, which the guest of `crates/guest` must reproduce; it
//! fails if the reply is not the greedy reply. `witness` makes the hints of mode checked for a
//! request, the result of every matrix product in the order of SPEC-0002, section 8, and writes
//! them to H as little-endian int32. The wall time goes to standard error.
//!
//! `check`, `tamper` and `sweep`, the native side of milestones M3 and M4, were commands of this
//! program until milestone M7. They need the digest of the hints, which is SP1's Poseidon2 since then
//! (`plan/DECISIONS.md`, D-011), and this program needs nothing of SP1: they are `intgpt2-sp1 check`,
//! `intgpt2-sp1 tamper --native` and `intgpt2-sp1 sweep` (`crates/sp1`), and this program says so if
//! asked for them. Their code is still here, in the library (`intgpt2_host::check_hints` and
//! `tamper`).

use std::process::ExitCode;
use std::time::Instant;

use intgpt2_host::{
    commitment, digests, format_request_file, greedy_replies, header, hex, hints_line,
    make_request, parse_request_file, parse_token_file, request_report, require_semantics, witness,
    AnyModel, Threaded,
};

const USAGE: &str = "usage:
  intgpt2 digests --weights FILE --tokens FILE [--layers] [--threads N]
  intgpt2 greedy  --weights FILE --tokens FILE [--new N] [--threads N]
  intgpt2 commit  --weights FILE
  intgpt2 make-request --weights FILE --tokens FILE --id ID --prompt N [--new N] [--threads N]
  intgpt2 request --weights FILE --request FILE [--threads N]
  intgpt2 witness --weights FILE --request FILE [--request FILE]... --out FILE [--threads N]";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().ok_or(USAGE)?.as_str();
    if matches!(mode, "check" | "tamper" | "sweep") {
        let flag = if mode == "tamper" { " --native" } else { "" };
        return Err(format!(
            "intgpt2 {mode} is intgpt2-sp1 {mode}{flag} since milestone M7 (crates/sp1): it needs the digest of the hints, SP1's Poseidon2, which this command cannot compute without SP1"
        ));
    }
    let (mut weights, mut tokens, mut layers, mut n_new, mut threads) =
        (None, None, false, 16usize, None);
    let (mut request, mut ident, mut n_prompt) = (None, None, None);
    // Milestone M12: `witness` takes --request several times, for the hints of a batch.
    let mut more_requests: Vec<String> = Vec::new();
    let mut out_file = None;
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
            "--request" => {
                let path = value("--request")?;
                if request.is_some() {
                    more_requests.push(path);
                } else {
                    request = Some(path);
                }
            }
            "--id" => ident = Some(value("--id")?),
            "--out" => out_file = Some(value("--out")?),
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
    if mode != "witness" && !more_requests.is_empty() {
        return Err(format!("only witness takes --request more than once\n{USAGE}"));
    }
    if mode == "witness" {
        let mut requests = vec![request.ok_or(USAGE)?];
        requests.append(&mut more_requests);
        let model = AnyModel::new(&data).map_err(|e| format!("weights file: {e:?}"))?;
        print!("{}", header(&data, &model));
        let out_file = out_file.ok_or(USAGE)?;
        // The hints of a batch are those of its requests, one after the other, in the order of
        // the options (SPEC-0002, section 10).
        let (mut hints, mut positions, mut greedy) = (Vec::new(), 0, true);
        for request in &requests {
            let text = std::fs::read_to_string(request).map_err(|e| format!("{request}: {e}"))?;
            let claim = parse_request_file(&text)?;
            if claim.commitment != commitment(&data) {
                return Err(format!(
                    "{request}: the request names another weights file: the commitments differ"
                ));
            }
            require_semantics(&model, &claim)?;
            positions += claim.prompt.len() + claim.reply.len();
            let mut w = witness(&data, &claim.prompt, &claim.reply, &mut prod)?;
            println!(
                "request prompt {} reply {} logits {} values {}",
                claim.prompt.len(),
                claim.reply.len(),
                hex(&w.logits_digest),
                claim.reply.len() * model.vocab()
            );
            greedy &= w.top == claim.reply;
            hints.append(&mut w.hints);
        }
        let bytes = intgpt2_check::hints_to_bytes(&hints);
        std::fs::write(&out_file, &bytes).map_err(|e| format!("{out_file}: {e}"))?;
        println!("{}", hints_line(&hints));
        let which = if requests.len() == 1 {
            "reply is the greedy reply".to_string()
        } else {
            format!("every reply of the {} requests is the greedy reply", requests.len())
        };
        println!("{which}: {}", if greedy { "yes" } else { "NO" });
        eprintln!(
                "intgpt2 witness: {positions} positions, {} threads, {:.2} s (weights file read before the clock started; writing {out_file} included)",
                prod.threads,
                start.elapsed().as_secs_f64()
            );
        if !greedy {
            return Err(
                "a reply is not the greedy reply of this model to its prompt".to_string(),
            );
        }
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
