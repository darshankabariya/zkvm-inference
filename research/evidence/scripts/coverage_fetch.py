"""Fetch what docs/08-model-coverage.md is made from: the most-downloaded text-generation models of the Hugging
Face Hub and the `config.json` of each (stage 1 of the roadmap, 11 Dec 2026).

    python3 -I research/evidence/scripts/coverage_fetch.py OUT_DIR [N]
    python3 -I research/evidence/scripts/coverage_fetch.py OUT_DIR --more
    python3 -I research/evidence/scripts/coverage_fetch.py OUT_DIR --also ID...

1. The list: `https://huggingface.co/api/models?pipeline_tag=text-generation&sort=downloads&direction=-1&limit=N`,
   with each model's downloads, tags, gating and the architecture its card names. The Hub's documentation gives
   `downloads` as the downloads of the last 30 days.
2. For each model, its own `config.json` at the head of its main branch; where it has none (a file of quantised
   weights in another format, for example), the `config.json` of the model its tags name as its base
   (`base_model:...`), up to three steps. Gated repositories are read with the token the Hugging Face client keeps
   on this machine, sent in a header and never printed or written anywhere.

3. With `--more`, a second pass over what the first wrote, for a model that gave no config by 2: a repository of
   GGUF files is read through the repository of the same name without the suffix `-GGUF`, where one exists, and its
   bases; a gated repository whose config the token may not read, through the ungated copy of the same name under
   `unsloth/`, where one exists. Then the commit of each `config.json` read is asked for (`X-Repo-Commit` of a HEAD
   request), into `commits.json`.

4. With `--also`, the `config.json` of each repository named and its commit, into `also.json`: the models that
   stage 2 is to describe, whether they are in the list or not.

Only `config.json` files and the list are fetched: never weights. Everything fetched goes to OUT_DIR, which should
be a new folder under `attachments/raw/` (ignored by git); the tracked record is written from it by
`model/coverage.py --record`. Standard library only.
"""

import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

API = "https://huggingface.co/api/models"
AGENT = "zkvm-inference-coverage-study/1"


def token():
    path = os.path.expanduser("~/.cache/huggingface/token")
    try:
        with open(path) as f:
            t = f.read().strip()
        return t or None
    except OSError:
        return None


def get(url, tok, tries=4):
    """The body of a GET, or None for a 401, 403 or 404."""
    for attempt in range(tries):
        req = urllib.request.Request(url, headers={"User-Agent": AGENT})
        if tok:
            req.add_header("Authorization", "Bearer " + tok)
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                return r.read()
        except urllib.error.HTTPError as e:
            if e.code in (401, 403, 404):
                return None
            if e.code == 429 or e.code >= 500:
                time.sleep(5 * (attempt + 1))
                continue
            raise
        except urllib.error.URLError:
            time.sleep(5 * (attempt + 1))
    raise RuntimeError("no answer after %d tries: %s" % (tries, url.split("?")[0]))


def head_commit(url, tok, tries=4):
    """The commit a HEAD request of a file names (`X-Repo-Commit`), or None."""
    for attempt in range(tries):
        req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": AGENT})
        if tok:
            req.add_header("Authorization", "Bearer " + tok)
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                return r.headers.get("X-Repo-Commit")
        except urllib.error.HTTPError as e:
            if e.code in (401, 403, 404):
                return None
            if e.code == 429 or e.code >= 500:
                time.sleep(5 * (attempt + 1))
                continue
            raise
        except urllib.error.URLError:
            time.sleep(5 * (attempt + 1))
    raise RuntimeError("no answer after %d tries: %s" % (tries, url))


def safe(name):
    return name.replace("/", "__")


def bases(tags):
    """The models a repository's tags name as its base, in their order."""
    out = []
    for t in tags or []:
        if t.startswith("base_model:"):
            rest = t[len("base_model:"):]
            # base_model:quantized:ORG/NAME, base_model:finetune:ORG/NAME, base_model:ORG/NAME, ...
            parts = rest.split(":")
            cand = parts[-1]
            if "/" in cand and cand not in out:
                out.append(cand)
    return out


def config_of(out, cand, tok):
    """The config of `cand`, read from OUT_DIR if fetched before, else fetched and kept there; None if none."""
    path = os.path.join(out, "configs", safe(cand) + ".json")
    if os.path.exists(path):
        with open(path, "rb") as f:
            raw = f.read()
    else:
        raw = get("https://huggingface.co/%s/resolve/main/config.json" % cand, tok)
        time.sleep(0.15)
        if raw is None:
            return None
        with open(path, "wb") as f:
            f.write(raw)
    try:
        return json.loads(raw)
    except ValueError:
        return None


def more(out):
    tok = token()
    path = os.path.join(out, "models.json")
    with open(path) as f:
        data = json.load(f)
    for r in data["models"]:
        if r["config_from"] is not None:
            continue
        mid = r["id"]
        if mid.lower().endswith("-gguf"):
            todo, rule = [mid[: -len("-gguf")]], "same name without -GGUF"
        elif r.get("gated"):
            todo, rule = ["unsloth/" + mid.split("/", 1)[1]], "ungated copy of the same name under unsloth/"
        else:
            continue
        seen = set()
        while todo and len(seen) < 4:
            cand = todo.pop(0)
            if cand in seen:
                continue
            seen.add(cand)
            if config_of(out, cand, tok) is not None:
                r["config_from"] = cand
                r["config_rule"] = rule
                break
            info = get(API + "/" + urllib.parse.quote(cand, safe="/") + "?expand[]=tags", None)
            time.sleep(0.15)
            if info is not None:
                todo.extend(bases(json.loads(info).get("tags")))
        print("%3d %-60s %s" % (r["rank"], mid, r["config_from"] or "NO CONFIG"), flush=True)
    commits = {}
    for r in data["models"]:
        src = r["config_from"]
        if src is None or src in commits:
            continue
        commits[src] = head_commit("https://huggingface.co/%s/resolve/main/config.json" % src, tok)
        time.sleep(0.15)
    data["more"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    with open(path, "w") as f:
        json.dump(data, f, indent=1)
    with open(os.path.join(out, "commits.json"), "w") as f:
        json.dump(commits, f, indent=1, sort_keys=True)
    print("commits %d, of which none: %d" % (len(commits), sum(1 for v in commits.values() if v is None)))


def also(out, ids):
    tok = token()
    path = os.path.join(out, "also.json")
    have = {}
    if os.path.exists(path):
        with open(path) as f:
            have = json.load(f)
    for mid in ids:
        cfg = config_of(out, mid, tok)
        commit = head_commit("https://huggingface.co/%s/resolve/main/config.json" % mid, tok) if cfg else None
        time.sleep(0.15)
        have[mid] = {"config": cfg is not None, "commit": commit,
                     "fetched": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
        print(mid, "config" if cfg is not None else "NO CONFIG", commit)
    with open(path, "w") as f:
        json.dump(have, f, indent=1, sort_keys=True)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out = sys.argv[1]
    if len(sys.argv) > 2 and sys.argv[2] == "--also":
        also(out, sys.argv[3:])
        return
    if len(sys.argv) > 2 and sys.argv[2] == "--more":
        more(out)
        return
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 200
    os.makedirs(os.path.join(out, "configs"), exist_ok=True)
    tok = token()
    params = [
        ("pipeline_tag", "text-generation"),
        ("sort", "downloads"),
        ("direction", "-1"),
        ("limit", str(n)),
    ]
    for e in ["downloads", "tags", "gated", "library_name", "config", "createdAt", "lastModified", "sha"]:
        params.append(("expand[]", e))
    url = API + "?" + urllib.parse.urlencode(params)
    stamp = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    body = get(url, None)
    models = json.loads(body)
    with open(os.path.join(out, "list.json"), "wb") as f:
        f.write(body)
    with open(os.path.join(out, "fetched.txt"), "w") as f:
        f.write("list %s\nurl %s\nmodels %d\n" % (stamp, url, len(models)))
    record = []
    for rank, m in enumerate(models, 1):
        mid = m["id"]
        chain = [mid]
        cfg, source, sha = None, None, m.get("sha")
        seen = set()
        todo = [mid]
        steps = 0
        while todo and steps < 4:
            cand = todo.pop(0)
            if cand in seen:
                continue
            seen.add(cand)
            steps += 1
            path = os.path.join(out, "configs", safe(cand) + ".json")
            if os.path.exists(path):
                with open(path, "rb") as f:
                    raw = f.read()
            else:
                raw = get("https://huggingface.co/%s/resolve/main/config.json" % cand, tok)
                time.sleep(0.15)
                if raw is not None:
                    with open(path, "wb") as f:
                        f.write(raw)
            if raw is not None:
                try:
                    cfg = json.loads(raw)
                    source = cand
                    break
                except ValueError:
                    cfg = None
            if cand == mid:
                todo.extend(bases(m.get("tags")))
            else:
                info = get(API + "/" + urllib.parse.quote(cand, safe="/") + "?expand[]=tags", None)
                time.sleep(0.15)
                if info is not None:
                    todo.extend(bases(json.loads(info).get("tags")))
            if cand != mid:
                chain.append(cand)
        record.append({
            "rank": rank,
            "id": mid,
            "downloads": m.get("downloads"),
            "gated": m.get("gated"),
            "library": m.get("library_name"),
            "sha": sha,
            "card_architectures": (m.get("config") or {}).get("architectures"),
            "card_model_type": (m.get("config") or {}).get("model_type"),
            "bases": bases(m.get("tags")),
            "config_from": source,
            "tags": m.get("tags"),
        })
        print("%3d %-60s %s" % (rank, mid, source or "NO CONFIG"), flush=True)
    with open(os.path.join(out, "models.json"), "w") as f:
        json.dump({"fetched": stamp, "url": url, "models": record}, f, indent=1)


if __name__ == "__main__":
    main()
