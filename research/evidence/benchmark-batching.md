# What the inference-proofs benchmark says about proving several requests together

Read on 28 Nov 2026 for milestone M12, item 2 (several requests in one proof), before anything was built for it
(`plan/BUILD-PLAN.md`, "Milestone M12"). The question: may the requests of a session be proved together, or must
each request have a proof of its own?

**Short answer.** The documents read do not require one proof per request. They let a system choose what one proof
covers, they hand a session's requests to the prover in one call, and they count a proof that covers several replies
once. They do not say in so many words that one proof may cover several *requests*; the sentences that come closest
are quoted below, with the one that can be read two ways. Nothing in this repository is submitted to the benchmark,
and no adapter exists here, so this is a reading, not a ruling by the benchmark's authors.

## What was read

| Document | Where | Version read |
|---|---|---|
| The page "Checks" | https://inferenceproofs.ai/checks | fetched 28 Nov 2026; SHA-256 of the page as served `d6c46a12...115a` |
| RFC-0005, the adapter contract | https://github.com/ai-verification-observatory/inference-proofs/blob/dae281125fc21bb9cc0136a0182ce40f2dc95c03/rfcs/0005-adapter-contract.md | commit `dae2811` (24 Nov 2026), "Created: 2026-11-03" |
| RFC-0017, requests, tasks and tested states | same repository and commit, `rfcs/0017-requests-tasks-and-tested-states.md` | "Created: 2026-11-10" |
| RFC-0018, the level 1 ladder | same repository and commit, `rfcs/0018-level-1-ladder.md` | "Created: 2026-11-10", amended to 23 Nov 2026 |

The commit is the head of the repository's default branch on 28 Nov 2026, as GitHub's API named it; the three
files were fetched from that branch the same minute, not by the commit's hash. The raw copies are in
`attachments/raw/m12-benchmark/`, which git ignores. RFC-0018 is long (146,534 bytes); it was searched for the words
"batch", "joined" and "at once" and read around each match, not read in full. Not read: RFC-0004 (metrics and
timing), RFC-0008, RFC-0011, RFC-0015 and the site's other pages.

## The sentences

All are short quotations; the words inside the quotation marks are the documents'.

| # | Where | Quotation | What it says for the question |
|---|---|---|---|
| 1 | RFC-0005, line 106 | "`proofs.granularity` specifies what a single proof directory represents: `request` means one proof per request, `sequence` means one proof per sequence, and `segment_grid` means one proof directory per sequence containing segment proofs plus a grid-check record" | What one proof covers is a property a system declares. The three values listed are one request, one sequence, and a grid of segments; a proof of several requests is not among them |
| 2 | RFC-0017, line 53 | "A system may emit one proof per request (as both v0.1 systems do) or multiple proofs per request." | Names fewer-than-one-request proofs, not more-than-one-request proofs |
| 3 | RFC-0018, SE-1 | "one `prove` invocation given all `N` slot requests at once" | The prover sees all requests of a session before it proves any, which is what a batch needs |
| 4 | RFC-0018, line 50 | "A session is complete when `prove` exits 0 and releases an accepted proof (or joined proof set, RFC-0017 INV-REQ-2) for every request." | **Can be read two ways.** "An accepted proof ... for every request" is met by one proof that covers every request, and equally by one proof each. "Joined proof set" points at INV-REQ-2, which is about several proofs of one request |
| 5 | the page "Checks", under "Proof size per reply" | "a proof covering multiple replies is counted once" | The benchmark's own figures allow for a proof that covers several replies, which is a proof of several requests when a request has one reply |
| 6 | RFC-0018, line 18 | "FlashProve releases proofs in batches of 24 roughly 171 s apart" | One of the two listed systems already proves requests in batches; the document says *releases in batches*, not *one proof per batch* |
| 7 | RFC-0005, line 179 | the `prove` call returns "`proofs[]`: `{proof_id, request_index, parts[], claimed_output, tokens_covered?}`" | Each proof record carries one `request_index`. Whether one proof file may be listed under several indices was not found |

## How cost is counted

The page "Checks" defines the headline figure as "Steady proving cost m divided by serving baseline b on the same
model", with m the "Mean GPU-seconds per proved reply (including generation) across 3 sessions", measured "from the
end of the first group to the end of the last group". RFC-0018, CO-1, defines the whole-session figure as "total
GPU-seconds from the start of `commit` to the release of the `N`-th proof divided by `N`".

Both divide a time by a number of replies. So a cost that a proof pays once for several requests, the hash of the
weights file or the passes of the check over the weight matrices here, is spread over those requests by the
benchmark's own arithmetic. That is this repository's reading of the two definitions; neither document says it of
batches.

## What it means for milestone M12

- The plan's instruction stands: build so that both work. One request is a batch of one, and the same guest
  program proves either.
- The two-way reading of row 4 and the missing answer of row 7 matter only to an adapter, which this repository
  does not have (`plan/BUILD-PLAN.md`, "What is deliberately out of scope"). They are written down as a question for
  whoever writes one: **may one proof file be released for several `request_index` values?** If not, the batch of
  one is the form to submit, and the batched figures of M12 are figures of this prover, not of the benchmark.
- Every multiple that this repository states is of one request proved alone, on the benchmark's request of
  512 + 512 tokens, unless the sentence says "per request of a batch".
