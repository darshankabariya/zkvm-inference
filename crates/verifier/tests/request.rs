//! The reader of request files against the one of `crates/host`, which the prover uses.

use std::path::PathBuf;

use intgpt2_claim::{Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_verifier::request::{parse_digest, parse_mode, parse_request};

fn tracked(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/requests")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn both(text: &str) -> (Result<Claim, String>, Result<Claim, String>) {
    (
        parse_request(text, MODE_PLAIN),
        intgpt2_host::parse_request_file(text),
    )
}

#[test]
fn the_tracked_requests_read_the_same() {
    for name in ["gpt2-16x16.txt", "gpt2-64x64.txt", "gpt2-512x512.txt"] {
        let text = tracked(name);
        let (here, host) = both(&text);
        assert_eq!(here, host, "{name}");
        let mut checked = here.unwrap();
        checked.mode = MODE_CHECKED;
        assert_eq!(parse_request(&text, MODE_CHECKED), Ok(checked), "{name}");
    }
}

#[test]
fn both_readers_refuse_the_same_damage() {
    let good = tracked("gpt2-16x16.txt");
    let line = |name: &str| {
        good.lines()
            .find(|l| l.starts_with(&format!("{name} ")))
            .unwrap()
            .to_string()
    };
    let mut damaged = vec![
        String::new(),
        "# only a comment\n".to_string(),
        format!("{good}other 1\n"),
        format!("{good}word\n"),
        good.replace("reply ", "reply -1 "),
        good.replace("prompt ", "prompt x "),
        good.replace("prompt ", "prompt  "),
        good.replace("reply ", "reply 4294967296 "),
        good.replace("commitment 9", "commitment g"),
        good.replace("commitment 9", "commitment "),
    ];
    for name in ["commitment", "semantics", "prompt", "reply"] {
        damaged.push(good.replace(&line(name), ""));
        damaged.push(format!("{good}{}\n", line(name)));
    }
    for text in damaged {
        let (here, host) = both(&text);
        assert!(here.is_err(), "accepted here: {text}");
        assert!(host.is_err(), "accepted by crates/host: {text}");
    }
    // Spaces around a line, comments and empty lines do not matter to either.
    let spaced = good.replace('\n', "  \n\n# comment\n");
    let (here, host) = both(&spaced);
    assert_eq!(here, host);
    assert!(here.is_ok());
}

#[test]
fn digests_and_modes() {
    assert_eq!(parse_mode("checked"), Some(MODE_CHECKED));
    assert_eq!(parse_mode("plain"), Some(MODE_PLAIN));
    assert_eq!(parse_mode("Checked"), None);
    let text: String = (0..32).map(|i| format!("{i:02x}")).collect();
    assert_eq!(parse_digest(&text), Some(std::array::from_fn(|i| i as u8)));
    assert_eq!(parse_digest(&text[..62]), None);
    assert_eq!(parse_digest(&format!("{text}00")), None);
    assert_eq!(parse_digest(&text.replace("1f", "1g")), None);
    assert_eq!(parse_digest(&text.replace("1f", "+f")), None);
}
