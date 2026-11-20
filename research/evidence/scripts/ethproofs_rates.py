import sys, json, os, statistics as st
d = sys.argv[1]
blocks = {}
for fn in sorted(os.listdir(d)):
    if fn.endswith(".json"):
        j = json.load(open(os.path.join(d, fn)))
        for b in (j["rows"] if isinstance(j, dict) else j):
            blocks[b["block_number"]] = b
bn = sorted(blocks)
ts = [blocks[n].get("timestamp") for n in bn if blocks[n].get("timestamp")]
print("blocks", len(bn), bn[0], "..", bn[-1], "|", min(ts), "..", max(ts))
per = {}
for n in bn:
    b = blocks[n]
    for p in b.get("proofs", []):
        if p.get("proof_status") != "proved" or not p.get("proving_time") or not p.get("proving_cycles"):
            continue
        c = p["cluster_version"]["cluster"]; z = p["cluster_version"]["zkvm_version"]
        k = (c["name"], z["zkvm"]["name"] + " " + z["version"], c["num_gpus"])
        per.setdefault(k, []).append((p["proving_cycles"], p["proving_time"] / 1000.0))
print("cluster | zkvm | gpus | n | mean s | mean Mcycles | sum cycles/sum s per GPU (M/s)")
for k, rows in sorted(per.items(), key=lambda kv: st.mean(t for _, t in kv[1])):
    sc = sum(c for c, _ in rows); stt = sum(t for _, t in rows)
    print(f"{k[0]} | {k[1]} | {k[2]} | {len(rows)} | {stt/len(rows):.2f} | {sc/len(rows)/1e6:.1f} | {sc/stt/k[2]/1e6:.2f}")
