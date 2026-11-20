import re, os, sys
root = sys.argv[1]
base = os.path.join(root, "circuit_defs", "unrolled_circuits")
fams = sorted(os.listdir(base))
for fam in fams:
    gen = None
    for dp, dn, fn in os.walk(os.path.join(base, fam)):
        for f in fn:
            if f.endswith(".rs") and "layout" in f.lower():
                p = os.path.join(dp, f)
                t = open(p, errors="replace").read()
                if "total_width" in t and "trace_len_log2" in t:
                    gen = (p, t)
    if not gen:
        print(fam, "| no generated layout file found"); continue
    p, t = gen
    out = {}
    for name in ["witness_layout", "memory_layout", "setup_layout", "stage_2_layout"]:
        i = t.find(name)
        m = None
        # the last total_width before the next top-level layout name is this layout's width
        seg_end = min([j for j in (t.find(n, i + 1) for n in ["witness_layout", "memory_layout", "setup_layout", "stage_2_layout", "trace_len_log2"]) if j > i] or [len(t)])
        ws = re.findall(r"total_width:\s*(\d+)", t[i:seg_end])
        out[name] = ws[-1] if ws else "?"
    tl = re.search(r"trace_len_log2:\s*(\d+)", t)
    print(fam, "|", " ".join(f"{k.replace('_layout','')}={v}" for k, v in out.items()), "| trace_len_log2 =", tl.group(1) if tl else "?", "|", os.path.relpath(p, root))
