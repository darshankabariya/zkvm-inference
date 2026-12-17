#!/usr/bin/env python3
"""Milestone M31: run one command on Linux and report the memory it took (scripts/m31-llama3-8b.sh).

Run: python3 -I scripts/m31-measure.py NAME COMMAND [ARGUMENT ...]

The command runs with this process's standard output and error. Every half second its memory is read from
/proc/PID/status (VmRSS, RssAnon, RssFile, RssShmem, VmSwap), summed over the command and its descendants. When it
ends, one line on standard error:

  RESULT linux_memory run=NAME exit=CODE wall_s=... maxrss_MB=... peak_rss_MB=... peak_anon_MB=... peak_file_MB=...
         peak_shmem_MB=... peak_swap_MB=... samples=N pswpout_pages=... swap_total_MB=... swap_free_MB=...

- maxrss_MB: the kernel's high mark of the command's resident memory (the rusage that wait4 returns, in units of
  1,024 bytes on Linux), the figure GNU time -v prints as "Maximum resident set size". It counts the resident pages
  of mapped files too.
- peak_anon_MB: the highest sample of the anonymous pages, the process's own memory (what macOS's time -l reports as
  "peak memory footprint" comes closest to it); peak_file_MB: of the mapped files' resident pages, which the kernel
  can drop; peak_rss_MB: of the two and the shared pages together. A peak between two samples is missed.
- pswpout_pages: the pages the machine swapped out while the command ran (/proc/vmstat), for the whole machine.
- When the command is `tensor model-memory` or `tensor model-prove` and an argument is a folder (its STORE), also
  peak_store_MB, the most bytes of files in that folder mapped by the command at once (/proc/PID/maps: the files are
  removed as soon as they are mapped, so a listing of the folder shows none; their size is what the disk must have
  room for), and peak_disk_MB, the most the folder's file system grew over its use at the start (statvfs; pages
  not yet written back are not counted, so it is the lower of the two).

MB is 10^6 bytes. Linux only. The exit code is the command's.
"""
import os
import sys
import time

FIELDS = ("VmRSS", "RssAnon", "RssFile", "RssShmem", "VmSwap")


def status(pid):
    """{field: kB} of /proc/PID/status, or None if the process is gone."""
    out = {}
    try:
        with open(f"/proc/{pid}/status", encoding="utf-8") as f:
            for line in f:
                key, _, rest = line.partition(":")
                if key in FIELDS:
                    out[key] = int(rest.split()[0])
    except (FileNotFoundError, ProcessLookupError, ValueError):
        return None
    return out


def descendants(pid):
    """pid and the processes below it, from /proc/PID/task/TID/children."""
    seen, todo = [], [pid]
    while todo:
        p = todo.pop()
        seen.append(p)
        try:
            for tid in os.listdir(f"/proc/{p}/task"):
                with open(f"/proc/{p}/task/{tid}/children", encoding="utf-8") as f:
                    todo.extend(int(c) for c in f.read().split())
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            pass
    return seen


def mapped_under(pid, folder):
    """Bytes of the files under `folder` that process `pid` maps."""
    total = 0
    try:
        with open(f"/proc/{pid}/maps", encoding="utf-8", errors="replace") as f:
            for line in f:
                parts = line.split(None, 5)
                if len(parts) == 6 and parts[5].startswith(folder):
                    lo, hi = parts[0].split("-")
                    total += int(hi, 16) - int(lo, 16)
    except (FileNotFoundError, ProcessLookupError, PermissionError):
        pass
    return total


def used_bytes(folder):
    st = os.statvfs(folder)
    return (st.f_blocks - st.f_bfree) * st.f_frsize


def vmstat(key):
    with open("/proc/vmstat", encoding="utf-8") as f:
        for line in f:
            name, value = line.split()
            if name == key:
                return int(value)
    return 0


def meminfo(key):
    with open("/proc/meminfo", encoding="utf-8") as f:
        for line in f:
            name, _, rest = line.partition(":")
            if name == key:
                return int(rest.split()[0])
    return 0


def main(argv):
    if len(argv) < 3 or not os.path.exists("/proc/vmstat"):
        sys.exit("usage: python3 -I scripts/m31-measure.py NAME COMMAND [ARGUMENT ...]  (Linux only)")
    name, cmd = argv[1], argv[2:]
    swapped = vmstat("pswpout")
    witness = any(a in ("model-memory", "model-prove") for a in cmd)
    folders = [os.path.realpath(a) + "/" for a in cmd[1:] if witness and os.path.isdir(a)]
    store = folders[0] if folders else None
    disk0 = used_bytes(store) if store else 0
    peak_store = peak_disk = 0
    start = time.monotonic()
    pid = os.posix_spawnp(cmd[0], cmd, dict(os.environ))
    peak = dict.fromkeys(FIELDS, 0)
    samples = 0
    while True:
        got, code, usage = os.wait4(pid, os.WNOHANG)
        if got == pid:
            break
        total = dict.fromkeys(FIELDS, 0)
        for p in descendants(pid):
            s = status(p)
            if s:
                for k in FIELDS:
                    total[k] += s.get(k, 0)
        for k in FIELDS:
            peak[k] = max(peak[k], total[k])
        if store:
            peak_store = max(peak_store, sum(mapped_under(p, store) for p in descendants(pid)))
            peak_disk = max(peak_disk, used_bytes(store) - disk0)
        samples += 1
        time.sleep(0.5)
    wall = time.monotonic() - start
    code = os.waitstatus_to_exitcode(code)
    mb = lambda kb: f"{kb * 1024 / 1e6:.1f}"
    print(f"RESULT linux_memory run={name} exit={code} wall_s={wall:.3f} maxrss_MB={mb(usage.ru_maxrss)} "
          f"peak_rss_MB={mb(peak['VmRSS'])} peak_anon_MB={mb(peak['RssAnon'])} peak_file_MB={mb(peak['RssFile'])} "
          f"peak_shmem_MB={mb(peak['RssShmem'])} peak_swap_MB={mb(peak['VmSwap'])} samples={samples} "
          f"pswpout_pages={vmstat('pswpout') - swapped} swap_total_MB={mb(meminfo('SwapTotal'))} "
          f"swap_free_MB={mb(meminfo('SwapFree'))}"
          + (f" peak_store_MB={peak_store / 1e6:.1f} peak_disk_MB={peak_disk / 1e6:.1f}" if store else ""),
          file=sys.stderr, flush=True)
    return code if code >= 0 else 128 - code


if __name__ == "__main__":
    sys.exit(main(sys.argv))
