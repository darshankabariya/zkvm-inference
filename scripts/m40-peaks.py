#!/usr/bin/env python3
"""Milestone M40 on a rented card: the card's memory in the session's two orders, from the samples of the card
(scripts/m40-session.sh, step 4).

Run: python3 -I scripts/m40-peaks.py SAMPLES SESSIONS BESIDE AFTER

SAMPLES is the samples' file of the rented run (scripts/m38-gpu.sh writes it): after comment lines starting with `#`,
one line a second, `UNIX,USE_%,MEMORY_MIB,` then `PID,PROCESS,MIB` for each process on the card, separated by `;`
(nvidia-smi's memory.used of the whole card, then each process's used_memory). SESSIONS is the file of the lines
`SESSION way=ORDER ... from_unix=T` and `SESSION way=ORDER ... to_unix=T exit=0` (scripts/m40-session.sh); BESIDE and
AFTER are the output of `tensor card-session` with CARD_SP1=beside and CARD_SP1=after, whose lines
`card_session_request` give each request's two proofs' times on the machine's clock and `card_session_before_sp1` the
moment before SP1's client starts (crates/tensor-host/src/card.rs).

It prints, for each order, the lines PEAK of the session and of its two phases: `tensor`, the samples inside a tensor
proof, and `sp1`, those inside an SP1 proof (under beside the five proofs of each kind take turns; under after the
tensor proofs come first, then the SP1 proofs). Each gives the number of samples, the card's highest memory, and the
highest of the tensor process, of SP1's GPU server (its process `sp1-gpu-server`) and of any other process, in MiB as
nvidia-smi gives them (measured). Then the line BEFORE: the session's own figures of the card just before SP1's
client starts (pool given back, card used, as the session's line gives them, MB) and the samples between that moment
and the first sample with SP1's server: the card's highest and the tensor process's highest there. A process is the
tensor process if its name ends with `/tensor` or is `tensor`, SP1's server if it ends with `sp1-gpu-server`. A
sample with a field that is not a number is counted as unreadable and left out. A session or a phase with no sample is
refused: its proofs ran between two samples, and no figure of it is printed.
"""
import sys

ORDERS = ("beside", "after")


def refuse(why):
    sys.exit(f"m40-peaks: {why}")


def words(line):
    """The fields `KEY=VALUE` of a line."""
    return dict(w.split("=", 1) for w in line.split() if "=" in w)


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read().splitlines()
    except OSError as e:
        refuse(f"{path}: {e.strerror}")


def kind(name):
    if name == "tensor" or name.endswith("/tensor"):
        return "tensor"
    if name.endswith("sp1-gpu-server"):
        return "sp1"
    return "other"


def samples(path):
    """[(unix, card MiB, {kind: MiB})] in order of time, and the number of unreadable lines."""
    out, bad = [], 0
    for line in read(path):
        if not line.strip() or line.startswith("#"):
            continue
        parts = line.split(",", 3)
        try:
            t, card = float(parts[0]), int(parts[2])
        except (IndexError, ValueError):
            bad += 1
            continue
        procs = {"tensor": 0, "sp1": 0, "other": 0}
        ok = True
        for entry in (parts[3].split(";") if len(parts) > 3 and parts[3] else []):
            f = entry.split(",")
            if len(f) != 3:
                ok = False
                break
            try:
                procs[kind(f[1])] += int(f[2])
            except ValueError:
                ok = False
                break
        if not ok:
            bad += 1
            continue
        out.append((t, card, procs))
    out.sort(key=lambda x: x[0])
    return out, bad


def sessions(path):
    """{order: (from, to)} of the sessions that ended with exit code 0."""
    got = {}
    for line in read(path):
        if not line.startswith("SESSION "):
            continue
        w = words(line)
        order = w.get("way")
        if order not in ORDERS:
            continue
        if "from_unix" in w:
            got.setdefault(order, {})["from"] = float(w["from_unix"])
        if "to_unix" in w:
            if w.get("exit") != "0":
                refuse(f"the session {order} did not end with exit code 0")
            got.setdefault(order, {})["to"] = float(w["to_unix"])
    for order in ORDERS:
        if set(got.get(order, {})) != {"from", "to"}:
            refuse(f"{path}: not the start and the end of the session {order}")
    return {o: (got[o]["from"], got[o]["to"]) for o in ORDERS}


def session_lines(path, order):
    """The session's windows: each request's tensor and SP1 proofs, and the line before SP1's client."""
    req, before, setup = [], [], []
    for line in read(path):
        if line.startswith("RESULT card_session_request "):
            req.append(words(line))
        elif line.startswith("RESULT card_session_before_sp1 "):
            before.append(words(line))
        elif line.startswith("RESULT card_session_setup "):
            setup.append(words(line))
    if len(before) != 1 or len(setup) != 1 or not req:
        refuse(f"{path}: not one session's lines")
    if before[0].get("sp1") != order or setup[0].get("sp1") != order:
        refuse(f"{path}: not a session with CARD_SP1={order}")
    try:
        tensor = [(float(r["tensor_from_unix"]), float(r["tensor_to_unix"])) for r in req]
        sp1 = [(float(r["sp1_from_unix"]), float(r["sp1_to_unix"])) for r in req]
        at = float(before[0]["unix"])
    except (KeyError, ValueError):
        refuse(f"{path}: a request's or the card's times are not numbers")
    return {"tensor": tensor, "sp1": sp1, "before": before[0], "at": at}


def inside(rows, windows):
    return [r for r in rows if any(a <= r[0] <= b for a, b in windows)]


def peak(rows):
    return {"rows": len(rows), "card": max(r[1] for r in rows),
            **{k: max(r[2][k] for r in rows) for k in ("tensor", "sp1", "other")}}


def figures(samples_path, sessions_path, paths):
    rows, bad = samples(samples_path)
    span = sessions(sessions_path)
    out = {"rows": len(rows), "unreadable": bad, "orders": {}}
    for order, path in zip(ORDERS, paths):
        s = session_lines(path, order)
        a, b = span[order]
        whole = inside(rows, [(a, b)])
        parts = {"session": whole, "tensor": inside(whole, s["tensor"]), "sp1": inside(whole, s["sp1"])}
        for part, got in parts.items():
            if not got:
                refuse(f"the session {order}: no sample inside its {part if part != 'session' else 'whole time'}")
        first_sp1 = min(t for t, _ in s["sp1"])
        gap = [r for r in whole if s["at"] <= r[0] < first_sp1]
        server_from = next((r[0] for r in gap if r[2]["sp1"] > 0), None)
        before = [r for r in gap if server_from is None or r[0] < server_from]
        out["orders"][order] = {"peaks": {k: peak(v) for k, v in parts.items()}, "line": s["before"], "at": s["at"],
                                "before": peak(before) if before else None, "span": (a, b)}
    return out


def report(f):
    print(f"SAMPLES rows={f['rows']} unreadable={f['unreadable']}")
    for order in ORDERS:
        o = f["orders"][order]
        for part, p in o["peaks"].items():
            print(f"PEAK session={order} part={part} rows={p['rows']} card_max_mib={p['card']} "
                  f"tensor_max_mib={p['tensor']} sp1_server_max_mib={p['sp1']} others_max_mib={p['other']}")
        line, b = o["line"], o["before"]
        own = " ".join(f"{k}={line.get(k, '')}" for k in ("given_back", "pool_before_MB", "pool_after_MB",
                                                          "pool_given_back_MB", "own_freed_MB", "card_used_MB",
                                                          "card_free_MB", "card_total_MB"))
        samp = (f"rows={b['rows']} card_max_mib={b['card']} tensor_max_mib={b['tensor']} sp1_server_max_mib={b['sp1']}"
                if b else "rows=0")
        print(f"BEFORE session={order} unix={o['at']:.3f} {own} {samp}")


def main(argv):
    if len(argv) != 5:
        sys.exit(__doc__.split("\n\n")[1])
    report(figures(argv[1], argv[2], argv[3:5]))


if __name__ == "__main__":
    main(sys.argv)
