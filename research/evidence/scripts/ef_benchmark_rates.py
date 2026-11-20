import sys, tarfile, json, collections, statistics as st
tar = tarfile.open(sys.argv[1], "r:gz")
dirs = collections.Counter()
recs = collections.defaultdict(dict)
for m in tar:
    if not m.isfile() or not m.name.endswith(".json"):
        continue
    parts = m.name.split("/")
    if "data" not in parts:
        continue
    i = parts.index("data")
    key = "/".join(parts[i:-1])
    if "1xL40s" not in key and "8x5090" not in key:
        continue
    if "10M-gas-limit" not in key:
        continue
    dirs[key] += 1
    try:
        j = json.load(tar.extractfile(m))
    except Exception:
        continue
    if isinstance(j, dict) and "name" in j:
        recs[key][j["name"]] = j
for k in sorted(dirs):
    print(dirs[k], k)
print()
def join(pk, ek):
    P = {n: r["proving"]["success"]["proving_time_ms"] / 1000 for n, r in recs[pk].items()
         if isinstance(r.get("proving"), dict) and "success" in r["proving"]}
    E = {n: r["execution"]["success"].get("total_num_cycles") for n, r in recs[ek].items()
         if isinstance(r.get("execution"), dict) and "success" in r["execution"]}
    common = [n for n in P if E.get(n)]
    sc = sum(E[n] for n in common); stt = sum(P[n] for n in common)
    dates = sorted(r.get("timestamp_completed", "")[:10] for r in recs[pk].values() if r.get("timestamp_completed"))
    print(f"{pk}\n  x {ek}\n  joined {len(common)} | sum cycles {sc:.4e} | sum prove s {stt:.1f} | {sc/stt/1e6:.3f} M cycles/s | dates {dates[0]}..{dates[-1]}")
for pk, ek in [a.split("@") for a in sys.argv[2:]]:
    join(pk, ek)
