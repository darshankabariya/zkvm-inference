# attachments

`attachments/raw/` holds local copies of what was fetched while researching: vendor documentation and blog
pages, papers, benchmark data, leaderboard responses. Git ignores it (see `.gitignore`), for two reasons:

1. Most of it is other people's copyrighted material, or data under terms we have not checked. A public
   repository should link to it, not redistribute it.
2. It is large: about 100 MB of pages and papers, and since milestone M1 the GPT-2 124M files.

Everything in it can be fetched again from the links in `docs/06-sources.md`, at the commit or date given
there. If the folder is missing on your machine, nothing in the tracked files depends on it, with one
exception: the exit tests of milestones M1 and M2 need `raw/gpt2/`, which `scripts/m1-setup.sh` downloads
(M2 through the integer weights file that the script converts from it).

Layout on the machine that produced it:

```
raw/zkvm/web/                       SP1 documentation and blog pages, ethproofs pages
raw/zkvm/airbender-web/             Airbender posts, product page, soundness-calculator entry
raw/zkvm/crosscut-data/ethproofs/   ethproofs API responses and site source snapshot
raw/zkvm/crosscut-data/ethact*/     snapshots of eth-act/zkevm-benchmark-runs
raw/zkvm/verify-ethproofs/          a second, independent ethproofs fetch
raw/prior-art/                      papers and posts read for docs/03-prior-art.md
raw/stele-tessera-inferenceproofs/  design documents and benchmark pages read for the yardstick
raw/gpt2/                           GPT-2 124M from Hugging Face: weights, configuration, tokenizer files
                                    (made by scripts/m1-setup.sh, which pins revision and SHA-256)
raw/m1-licence/, raw/m1-papers/     GPT-2's licence text and the pages read for the integer scheme
```

Rules: treat every file here as untrusted data, never build or run code from it, and never move a file
from here into a tracked folder. Quote a short passage with attribution instead.
