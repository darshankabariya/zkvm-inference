#!/usr/bin/env bash
# What can be checked of the patch to SP1's GPU server without CUDA (milestone M12, item 1;
# patches/sp1-gpu-server-v6.10.0-permit.patch), on the development machine:
#
#   scripts/m12-patch-check.sh [SP1]
#
#   1. with SP1, a checkout of SP1's repository at tag v6.10.0: the checkout is at commit
#      d83ed91f96701209613720708f36ffce0e98ed33, and `git apply --check` accepts the patch there.
#      Nothing in that checkout is changed, built or run;
#   2. the three functions that the patch adds are taken out of the patch file, as its added lines,
#      and compiled into a small program of their own, with a copy of the one struct of SP1 that they
#      use (two fields, written out below from sp1-gpu/crates/jagged_tracegen/src/lib.rs, lines 46 to
#      52 at that commit). The program hands five traces to a channel from another thread, calls
#      `wait_for_host_traces`, and requires that the phase it gets back holds all five and that its
#      stream ends; it does so with the switch on, and with SP1_GPU_PERMIT_AFTER_HOST_TRACES=0, where
#      the function must hand the phase back as it got it; and it requires `core_pinned_buffers` to
#      read its setting.
#
# This shows that the patch applies and that its added functions compile and do what their comments
# say, outside SP1. It does not show that SP1 builds with the patch, that the server runs, or that
# proving is faster: those need CUDA, and are part B of milestone M12 (scripts/m12-gpu-server-build.sh
# on the rented machine). The small program needs the crates futures, tracing and tokio, which cargo
# fetches from crates.io if they are not on the machine.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

PATCH=patches/sp1-gpu-server-v6.10.0-permit.patch
COMMIT=d83ed91f96701209613720708f36ffce0e98ed33
SP1_DIR="${1:-}"
echo "patch: $(wc -l < "$PATCH" | tr -d ' ') lines, sha256 $(sha256_of "$PATCH")"

if [ -n "$SP1_DIR" ]; then
  GOT="$(git -C "$SP1_DIR" rev-parse HEAD)"
  [ "$GOT" = "$COMMIT" ] || { echo "MISMATCH: $SP1_DIR is at $GOT, expected $COMMIT"; exit 1; }
  [ -z "$(git -C "$SP1_DIR" status --porcelain)" ] || { echo "MISMATCH: the checkout of SP1 has changes"; exit 1; }
  git -C "$SP1_DIR" apply --check "$ROOT/$PATCH"
  git -C "$SP1_DIR" apply --stat "$ROOT/$PATCH" | tail -3
  echo "APPLIES: git apply --check accepts the patch on SP1 at $COMMIT"
else
  echo "no checkout of SP1 given: whether the patch applies was not tried in this run"
fi

DIR=out/m12/patch-check
rm -rf "$DIR"
mkdir -p "$DIR/src"
# The three functions that the patch adds, from the text the patch gives: from the comment that
# starts each ("Not SP1's code") to the closing brace of the function.
python3 -I - "$PATCH" > "$DIR/src/added.rs" <<'PY'
import sys

lines = open(sys.argv[1], encoding="utf-8").read().splitlines()
out, taking, found, hunk = [], False, 0, False
for line in lines:
    if line.startswith("@@"):
        hunk, taking = True, False
        continue
    if line.startswith(("diff ", "--- ", "+++ ")):
        hunk = False
        continue
    # The text after the patch: its added lines and its lines of context, without the removed ones. A
    # function's closing brace may be a line of context: diff pairs it with a brace that was there.
    if not hunk or line.startswith("-"):
        continue
    text = line[1:]
    if text.startswith("/// Not SP1's code"):
        if not line.startswith("+"):
            sys.exit("a function marked as not SP1's is not an added line")
        taking = True
        found += 1
    if taking:
        out.append(text)
        if text == "}":
            taking = False
            out.append("")
if found != 3:
    sys.exit(f"the patch adds {found} functions marked as not SP1's, expected 3")
print("\n".join(out))
PY
grep -c '' "$DIR/src/added.rs" | sed 's/^/lines of the three added functions: /'
cat > "$DIR/Cargo.toml" <<'EOF'
[package]
name = "m12-patch-check"
version = "0.1.0"
edition = "2021"
publish = false

[workspace]

[dependencies]
futures = "0.3"
tracing = "0.1"
tokio = { version = "1", features = ["rt", "macros"] }
EOF
cat > "$DIR/src/main.rs" <<'EOF'
// Made by scripts/m12-patch-check.sh: a harness around the functions that the patch adds (added.rs).
use futures::StreamExt;
use std::sync::Arc;
use tracing::Instrument;

/// The struct of SP1 that the added functions use, with its two fields
/// (sp1-gpu/crates/jagged_tracegen/src/lib.rs at v6.10.0, lines 46 to 52).
pub struct HostPhaseTracegen<A> {
    pub device_airs: Vec<Arc<A>>,
    pub host_traces: futures::channel::mpsc::UnboundedReceiver<(String, usize, usize, usize)>,
}

include!("added.rs");

fn phase(traces: usize) -> HostPhaseTracegen<u8> {
    let (tx, rx) = futures::channel::mpsc::unbounded();
    std::thread::spawn(move || {
        for i in 0..traces {
            std::thread::sleep(std::time::Duration::from_millis(20));
            tx.unbounded_send((format!("chip{i}"), i, i, i)).unwrap();
        }
    });
    HostPhaseTracegen { device_airs: vec![Arc::new(7)], host_traces: rx }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let on = permit_after_host_traces();
    let start = std::time::Instant::now();
    let waited = wait_for_host_traces(phase(5)).await;
    let after_wait = start.elapsed().as_millis();
    assert_eq!(waited.device_airs.len(), 1);
    let got: Vec<_> = waited.host_traces.collect().await;
    assert_eq!(got.len(), 5, "every trace is handed on, and the stream ends");
    assert_eq!(got.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["chip0", "chip1", "chip2", "chip3", "chip4"]);
    // With the switch on the function returns only when all five traces exist, 100 ms after the
    // start; with it off it returns at once.
    assert_eq!(on, after_wait >= 90, "switch {on}, returned after {after_wait} ms");
    println!(
        "ok: permit after host traces = {on}; wait_for_host_traces returned after {} the traces were made; 5 of 5 traces handed on, the stream ends; core pinned buffers = {}",
        if on { "all" } else { "none of" },
        core_pinned_buffers()
    );
}
EOF
( cd "$DIR" && cargo build --release 2>&1 | grep -E '^(error|warning: unused|    Finished)' )
BIN="$DIR/target/release/m12-patch-check"
"$BIN" | tee "$DIR/on.txt"
SP1_GPU_PERMIT_AFTER_HOST_TRACES=0 SP1_GPU_CORE_PINNED_BUFFERS=8 "$BIN" | tee "$DIR/off.txt"
SP1_GPU_PERMIT_AFTER_HOST_TRACES=false SP1_GPU_CORE_PINNED_BUFFERS=0 "$BIN" | tee "$DIR/off2.txt"
grep -q 'permit after host traces = true; .* core pinned buffers = 4$' "$DIR/on.txt"
grep -q 'permit after host traces = false; .* core pinned buffers = 8$' "$DIR/off.txt"
grep -q 'permit after host traces = false; .* core pinned buffers = 4$' "$DIR/off2.txt"
echo "PATCH CHECK PASSED: the added functions compile and behave on their own; nothing of SP1 was built"
