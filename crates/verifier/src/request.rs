//! The public inputs as the caller states them: a request file, and the model commitment, the
//! semantics identifier and the mode the caller asks for.
//!
//! The format of a request file is the one of `crates/host` (`parse_request_file`). It is read
//! here a second time, so that the verifier depends on no code of the model; a test compares the
//! two readers (`tests/request.rs`).

use intgpt2_claim::{Claim, DIGEST_BYTES, MODE_CHECKED, MODE_PLAIN};

/// 64 hexadecimal digits as 32 bytes.
pub fn parse_digest(text: &str) -> Option<[u8; DIGEST_BYTES]> {
    if text.len() != 2 * DIGEST_BYTES || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; DIGEST_BYTES];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// `plain` or `checked` as the number the claim holds.
pub fn parse_mode(text: &str) -> Option<u32> {
    match text {
        "plain" => Some(MODE_PLAIN),
        "checked" => Some(MODE_CHECKED),
        _ => None,
    }
}

/// The mode of a claim in words.
pub fn mode_name(mode: u32) -> &'static str {
    match mode {
        MODE_PLAIN => "plain",
        MODE_CHECKED => "checked",
        _ => "unknown",
    }
}

/// Reads a request file into a claim of the given mode.
///
/// Lines starting with '#' are comments. The others are, in any order and once each, `commitment`
/// with 64 hexadecimal digits, `semantics` with the identifier, and `prompt` and `reply` with
/// token ids separated by single spaces.
pub fn parse_request(text: &str, mode: u32) -> Result<Claim, String> {
    let (mut commitment, mut semantics, mut prompt, mut reply) = (None, None, None, None);
    let ids = |name: &str, rest: &str| -> Result<Vec<u32>, String> {
        rest.split(' ')
            .map(|w| {
                w.parse()
                    .map_err(|e| format!("request file: {name}: {w:?}: {e}"))
            })
            .collect()
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, rest) = line
            .split_once(' ')
            .ok_or_else(|| format!("request file: {line:?}"))?;
        let again = match name {
            "commitment" => {
                let digest = parse_digest(rest)
                    .ok_or("request file: commitment is not 64 hexadecimal digits")?;
                commitment.replace(digest).is_some()
            }
            "semantics" => semantics.replace(rest.as_bytes().to_vec()).is_some(),
            "prompt" => prompt.replace(ids(name, rest)?).is_some(),
            "reply" => reply.replace(ids(name, rest)?).is_some(),
            other => return Err(format!("request file: unknown line {other:?}")),
        };
        if again {
            return Err(format!("request file: {name} given twice"));
        }
    }
    let missing = |name: &str| format!("request file: no {name} line");
    Ok(Claim {
        mode,
        commitment: commitment.ok_or_else(|| missing("commitment"))?,
        semantics: semantics.ok_or_else(|| missing("semantics"))?,
        prompt: prompt.ok_or_else(|| missing("prompt"))?,
        reply: reply.ok_or_else(|| missing("reply"))?,
    })
}
