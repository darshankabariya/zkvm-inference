//! Milestone M41: the time of the batching (the prover's phase "batching", `tensor_model_prove::commit::batch`) in the
//! card's engine, at a model's sizes, from the statement alone: no witness and no weights.
//!
//! `tensor card-batching TOKENS REPLY PIECE [request|R|both] [all|off] [runs=K] [profile]` (the feature card-host; the
//! card's table with the feature card). The claims are those a request's proof leaves on the request's commitment and
//! on R's, segment for segment, as `tensor model-memory-form` counts them (`memory::claimed`), each at a random point.
//! The cells are random 32-bit integers; every segment of one length reads the cells of one segment of that length
//! held in the table's memory (`Synth`), so a column made again reads its 2^h entries as the engine's do while the
//! table holds one segment a length. R's columns are made as the request's are: R's own way, from its int8 copy
//! (`CardEngine::r_column`), is not run here. The values claimed are not the cells' and the engine is told not to
//! check its rounds (`strict` off): its passes and rounds are the prover's, on other values. `all` holds the
//! request's values as `CARD_MEMORY=all` does (pass 1 on the claims' tables, pass 2 on each column made again);
//! `off` as milestone M36's engine (every column held, each streamed round over every claimed column). The setting N
//! batches as `all` does. Each run is timed whole, the card waited for; the engine's laps are its own. With `profile`
//! each function of the table waits for the card and is timed (`tensor_card::profile`). No security claim.
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use tensor_card::engine::{CardEngine, Lay, Memory};
use tensor_model::desc::Template;
use tensor_model_prove::commit::Columns;
use tensor_model_prove::engine::{Engine, Which};
use tensor_model_prove::prover::HOLD;
use tensor_model_prove::store::Store;
use tensor_model_prove::witness::{Counter, Statement};
use tensor_prove::prover::{Ctx, Writer};
use tensor_verify::field::{Gl, Gl2, G};
use tensor_verify::layout::Layout;
use tensor_verify::sponge::Sponge;
use tensor_verify::verifier::Claim;

use crate::memory::claimed;
use crate::model::{description, piece_of};
use crate::Native;

/// The columns of a layout, each segment's entries read from the segment of `store` that holds its length.
struct Synth<'a> {
    store: &'a Store,
    n: u32,
    h: u32,
    cols: usize,
    /// Each column's pieces, as `tensor_model_prove::commit::Segments` makes them, the segment that of `store`.
    by_col: Vec<Vec<(usize, usize, usize, usize)>>,
}

impl<'a> Synth<'a> {
    fn new(store: &'a Store, lay: &Layout<usize>, backing: &BTreeMap<u32, usize>) -> Self {
        let mut by_col = vec![Vec::new(); lay.cols];
        let height = 1usize << lay.h;
        for &(_, log, off) in &lay.segs {
            let (len, s) = (1usize << log, backing[&log]);
            let mut from = 0;
            while from < len {
                let at = off + from;
                let (c, in_col) = (at >> lay.h, at & (height - 1));
                let n = (len - from).min(height - in_col);
                by_col[c].push((s, from, in_col, n));
                from += n;
            }
        }
        Synth { store, n: lay.n, h: lay.h, cols: lay.cols, by_col }
    }
}

impl Columns for Synth<'_> {
    fn n(&self) -> u32 {
        self.n
    }
    fn h(&self) -> u32 {
        self.h
    }
    fn cols(&self) -> usize {
        self.cols
    }
    fn col(&self, c: usize) -> Vec<Gl> {
        let mut v = vec![Gl(0); 1usize << self.h];
        for &(s, from, at, n) in &self.by_col[c] {
            v[at..at + n].copy_from_slice(&self.store.seg(s)[from..from + n]);
        }
        v
    }
    fn pieces(&self, c: usize) -> Option<&[(usize, usize, usize, usize)]> {
        Some(&self.by_col[c])
    }
}

fn rng(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed >> 11
}

fn ext(s: &mut u64) -> Gl2 {
    Gl2([rng(s) % G, rng(s) % G])
}

/// What one part's batching is given.
struct Part<'a> {
    name: &'static str,
    lay: Layout<usize>,
    /// The segment of each claim, in the prover's order.
    claims: &'a [usize],
}

/// `tensor card-batching TOKENS REPLY PIECE [request|R|both] [all|off] [runs=K] [profile]`: see the module's text.
/// `DESCRIPTION` names the model (GPT-2 124M's if not given) and `LOG_E` the exceptions' log (the most a proof may
/// name if not given), as `tensor model-memory-form` reads them.
pub fn batching_cmd(tokens: &str, reply: &str, piece: &str, options: &[&str]) -> Result<(), String> {
    let pow2 = |s: &str| s.parse::<usize>().ok().filter(|n| n.is_power_of_two()).ok_or_else(|| format!("{s}: a power of two"));
    let (tn, rn) = (pow2(tokens)?, pow2(reply)?);
    if rn >= tn {
        return Err(format!("a reply of {rn} tokens in a request of {tn}: the prompt has one at least"));
    }
    let piece = piece_of(piece)?;
    let (mut parts, mut memory, mut runs, mut timed) = (vec!["request", "R"], Memory::All, 2usize, false);
    for o in options {
        match *o {
            "request" => parts = vec!["request"],
            "R" => parts = vec!["R"],
            "both" => parts = vec!["request", "R"],
            "all" => memory = Memory::All,
            "off" => memory = Memory::Off,
            "profile" => timed = true,
            o if o.starts_with("runs=") => {
                runs = o[5..].parse::<usize>().ok().filter(|&k| (1..=10).contains(&k)).ok_or_else(|| format!("{o}: runs=1 to runs=10"))?
            }
            other => return Err(format!("card-batching: the option {other} is not request, R, both, all, off, runs=K or profile")),
        }
    }
    let log_e = match std::env::var("LOG_E") {
        Ok(v) => v.parse::<u32>().ok().filter(|&e| e <= 20).ok_or_else(|| format!("LOG_E={v}: a number from 0 to 20"))?,
        Err(_) => 20,
    };
    let desc = description()?;
    let template = tensor_model::desc::Desc::parse(&desc).and_then(|d| d.template())?;
    let dims = tensor_model::gpt2::Dims { log_t: tn.trailing_zeros(), log_r: rn.trailing_zeros(), log_e };
    let run = Bench { tn, rn, piece, parts, memory, runs, timed, log_e };
    match template {
        Template::Gpt2(s) => {
            if dims.log_t > s.max_log_t() {
                return Err(format!("{tn} tokens: above the model's {}", 1usize << s.max_log_t()));
            }
            bench(&tensor_model::gpt2::model(s, dims), &run)
        }
        Template::Rotary(s) => {
            if dims.log_t > s.max_log_t() {
                return Err(format!("{tn} tokens: above the model's {}", 1usize << s.max_log_t()));
            }
            bench(&tensor_model::rotary::model(s, dims), &run)
        }
    }
}

struct Bench {
    tn: usize,
    rn: usize,
    piece: u32,
    parts: Vec<&'static str>,
    memory: Memory,
    runs: usize,
    timed: bool,
    log_e: u32,
}

fn bench<M: Statement>(tm: &M, run: &Bench) -> Result<(), String> {
    let circ = tm.circuit();
    let shapes = circ.shapes();
    let args = circ.args(&shapes, run.piece).ok_or_else(|| format!("a piece of 2^{} is below a lookup's leaves", run.piece))?;
    let (on_c, on_r) = claimed(circ, &args, &shapes);
    let (t, table) = crate::card::table();
    let t = if run.timed {
        tensor_card::profile::wait(true);
        tensor_card::profile::timed(t)
    } else {
        t
    };
    tensor_card::warm(t);
    let setting = if run.memory == Memory::Off { "off" } else { "all" };
    let pre = format!("T={} R={} piece={} log_e={} setting={setting} table={table}", run.tn, run.rn, run.piece, run.log_e);
    for name in &run.parts {
        let part = match *name {
            "request" => Part { name: "request", lay: circ.request_layout(), claims: &on_c },
            _ => Part { name: "R", lay: circ.weights_layout(), claims: &on_r },
        };
        one(t, &part, run, &pre)?;
    }
    Ok(())
}

fn one(t: &'static tensor_card::Table, part: &Part, run: &Bench, pre: &str) -> Result<(), String> {
    let lay = &part.lay;
    let (n, h) = (lay.n, lay.h);
    let j = n.saturating_sub(HOLD).clamp(1, h);
    let mut seed = 0x4d41u64 ^ ((n as u64) << 32);
    // One segment of each length, of random 32-bit integers.
    let logs: BTreeSet<u32> = lay.segs.iter().map(|&(_, log, _)| log).collect();
    let backing: BTreeMap<u32, usize> = logs.iter().enumerate().map(|(k, &l)| (l, k)).collect();
    let lens: Vec<usize> = logs.iter().map(|&l| 1usize << l).collect();
    let mut store = Store::absent(&lens);
    for (k, &l) in logs.iter().enumerate() {
        store.put(k, (0..1usize << l).map(|_| Gl(rng(&mut seed) % (1 << 31))).collect());
    }
    let src = Synth::new(&store, lay, &backing);
    // Each claim on its segment, at a random point.
    let mut at = BTreeMap::new();
    for &(s, log, off) in &lay.segs {
        at.insert(s, (log, off));
    }
    let claims: Vec<Claim> = part
        .claims
        .iter()
        .map(|s| {
            let (log, offset) = at[s];
            Claim { log, offset, point: (0..log).map(|_| ext(&mut seed)).collect(), value: ext(&mut seed) }
        })
        .collect();
    // The claims by their segment's log, and the units of the claims' tables (memory.rs, `units`).
    let mut by_log: BTreeMap<u32, usize> = BTreeMap::new();
    let mut blocks = BTreeSet::new();
    let mut long = 0usize;
    for c in &claims {
        *by_log.entry(c.log).or_default() += 1;
        if c.log >= j {
            long += 1;
        } else {
            blocks.insert(c.offset >> j);
        }
    }
    let units = long + blocks.len();
    let entries: u128 = claims.iter().filter(|c| c.log >= j).map(|c| 1u128 << c.log).sum();
    let claimed_cols: BTreeSet<usize> = claims.iter().map(|c| c.offset >> h).collect();
    println!(
        "RESULT card_batching_shape {pre} part={} n={n} h={h} j={j} columns={} claimed_columns={} claims={} long_claims={long} short_blocks={} units={units} long_entries={entries} backing_segments={}",
        part.name,
        lay.cols,
        claimed_cols.len(),
        claims.len(),
        blocks.len(),
        logs.len()
    );
    let hist: Vec<String> = by_log.iter().map(|(l, k)| format!("{l}:{k}")).collect();
    println!("RESULT card_batching_logs {pre} part={} claims_by_log={}", part.name, hist.join(","));
    let mut eng = CardEngine::with(t, Lay::Card);
    eng.cells(&store);
    let mut eng = if run.memory == Memory::Off { eng } else { eng.memory(Memory::All) };
    let mut first: Option<Vec<u64>> = None;
    for k in 1..=run.runs {
        tensor_card::profile::reset();
        tensor_card::engine::bufs_reset();
        eng.host.clear();
        let mut cx = Ctx { t: Sponge::new(Native::default()), w: Writer::default() };
        let t0 = Instant::now();
        let (rho, y) = eng.batch(&mut cx, Which::Request, &src, &claims, false, HOLD);
        tensor_card::sync();
        let secs = t0.elapsed().as_secs_f64();
        let laps: Vec<String> = eng.host.iter().map(|(name, d)| format!("{}={:.3}", name.replace([' ', ':', '\''], "_"), d.as_secs_f64())).collect();
        let tables = eng.host.iter().find(|(name, _)| *name == "batching: the claims' tables").map_or(0.0, |(_, d)| d.as_secs_f64());
        // The words of the run, its point and its value: each run's must be the first's.
        let words: Vec<u64> = cx.w.words.iter().copied().chain(rho.iter().flat_map(|r| r.0)).chain(y.0).collect();
        let same = match &first {
            None => {
                first = Some(words);
                "first"
            }
            Some(w) if *w == words => "yes",
            Some(_) => "no",
        };
        println!(
            "RESULT card_batching {pre} part={} run={k} seconds={secs:.3} claims_tables_seconds={tables:.3} bufs_peak_MB={:.1} same_as_first={same} laps={}",
            part.name,
            tensor_card::engine::bufs_peak() as f64 / 1e6,
            if laps.is_empty() { "none".to_string() } else { laps.join(",") }
        );
        if same == "no" {
            return Err(format!("{}: run {k}'s words are not the first run's", part.name));
        }
        if run.timed {
            for (scope, func, calls, s) in tensor_card::profile::report() {
                println!("RESULT card_batching_fn {pre} part={} run={k} scope={} fn={func} calls={calls} seconds={s:.4}", part.name, scope.replace(' ', "_"));
            }
        }
    }
    Ok(())
}
