# Build plan of milestones M0 to M13

The plans of the first prover's milestones, written 21 to 29 Nov 2026, each before its milestone started. All
fourteen are done. The full text left the tree on 29 Nov 2026 and is kept in git:

```
git show eec4ad1:plan/BUILD-PLAN.md
```

Code comments, scripts and records cite its sections by name. They are, in that file:

| Section | What it held |
|---|---|
| "Milestones", "Status", "Stop rules" | M0 to M6: exit tests, time guesses, the stop rules (M1: fidelity below 80 %; M3: more than 10 times the estimate) |
| "What is deliberately out of scope" | zero knowledge, sampling, larger models, a precompile, a second zkVM, the benchmark adapter |
| "Milestones M7 and M8" | a cheaper guest in the executor; its program on a GPU |
| "Milestone M9" | feed the GPU: SP1's GPU server read, configurations to measure |
| "Milestone M10" | a second architecture: the model, "What must not change", parts A and B |
| "Milestone M11" | going public |
| "Milestone M12" | Stage 2 complete: items 1 to 4, "What must not change", parts A and B, the exit test |
| "Milestone M13" | cost the inner-product precompile: "What must not change", the work, the exit test |

Each milestone's result is in its record under [`research/runs/`](../research/runs/); the table of milestones,
with their pull requests, is in [`ROADMAP.md`](ROADMAP.md), "Done". What comes next is in
[`ROADMAP.md`](ROADMAP.md).
