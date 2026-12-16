#!/usr/bin/env python3
"""Turns the lines of the SALVO_NU_VIEW hook (crates/salvo-core/src/nu_view.rs)
into counts per record kind and area, and the listing files
`notes/NU-N23-sites-<kind>.txt` (named-unions build, N23b slice b1).

    tools/nu_view_report.py --out notes --in std=tmp/nuv/std.tsv --in examples:json=tmp/nuv/ex.tsv

An input is `area[:program]=file`; the area names one of std, modules,
examples, check, run, emit, corpus, inline, docs, demo. The area of a line from
the test-suite input `cargo` comes from its context (`check/`, `run/`, `emit-`).
`--only AREA` restricts the report to one area; `--zero` exits 1 when P, W, L,
R, PU or B! is not zero (a move out of a view is a P) in what was read (the guard after each sweep area).
"""
import argparse
import collections
import os
import re
import sys

KINDS = ["P", "PO", "PX", "B", "B!", "U", "W", "L", "R", "PU", "Q", "K", "O", "T"]
GUARD = ["P", "W", "L", "R", "PU", "B!"]
CHECK_RS = "crates/salvo-core/src/check.rs"


def enclosing_fns(path):
    """Line -> name of the enclosing `fn` of check.rs, for the site kind of a P record."""
    names = []
    try:
        with open(path, encoding="utf-8") as f:
            for i, line in enumerate(f, 1):
                m = re.match(r"\s*(?:pub(?:\([a-z]+\))? )?fn (\w+)", line)
                if m:
                    names.append((i, m.group(1)))
    except OSError:
        pass
    return names


def fn_at(names, line):
    best = "?"
    for i, n in names:
        if i > line:
            break
        best = n
    return best


def area_of(label, ctx, place):
    if place.startswith("<std>/") or ctx == "std":
        return "std"
    if label != "cargo":
        return label.split(":")[0]
    if ctx.startswith("corpus:"):
        if "salvo-cli/tests/run" in ctx:
            return "run"
        if "tests/emit" in ctx:
            return "emit"
        return "corpus"
    if ctx.startswith("check/"):
        return "check"
    if ctx.startswith("run/"):
        return "run"
    if ctx.startswith("emit-"):
        return "emit"
    if ctx == "std" or place.startswith("<std>/"):
        return "std"
    return "inline"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default="notes")
    ap.add_argument("--in", dest="inputs", action="append", default=[])
    ap.add_argument("--only")
    ap.add_argument("--zero", action="store_true")
    ap.add_argument("--root", default=".")
    args = ap.parse_args()
    names = enclosing_fns(os.path.join(args.root, CHECK_RS))
    seen = set()
    # A read on the line of an `over` call belongs to the leaf, which keeps its own reading (Q4 (b)): PO, not P.
    overs = set()
    for spec in args.inputs:
        try:
            for raw in open(spec.split("=", 1)[1], encoding="utf-8").read().splitlines():
                f = raw.split("\t")
                if len(f) == 7 and f[0] == "O":
                    overs.add((f[3], f[2].rsplit(":", 1)[0]))
        except OSError:
            pass
    counts = collections.defaultdict(collections.Counter)
    sites = collections.defaultdict(list)
    for spec in args.inputs:
        label, path = spec.split("=", 1)
        try:
            lines = open(path, encoding="utf-8").read().splitlines()
        except OSError:
            continue
        for raw in lines:
            f = raw.split("\t")
            if len(f) != 7:
                continue
            kind, ctx, place, digest, name, arm, detail = f
            if kind == "P" and (digest, place.rsplit(":", 1)[0]) in overs:
                kind = "PO"
            area = area_of(label, ctx, place)
            if args.only and area != args.only:
                continue
            key = (kind, place, digest, name, arm, detail)
            if key in seen:
                continue
            seen.add(key)
            m = re.match(r"check\.rs:(\d+)(.*)$", detail)
            if m:
                detail = f"{fn_at(names, int(m.group(1)))}@check.rs:{m.group(1)}{m.group(2)}"
            counts[area][kind] += 1
            sites[kind].append("\t".join([area, label, ctx, place, name, arm, detail]))
    os.makedirs(args.out, exist_ok=True)
    for kind in KINDS:
        safe = kind.replace("!", "bang")
        with open(os.path.join(args.out, f"NU-N23-sites-{safe}.txt"), "w") as out:
            out.write("\n".join(sorted(sites[kind])) + ("\n" if sites[kind] else ""))
    areas = sorted(counts)
    print("area".ljust(10) + "".join(k.rjust(7) for k in KINDS))
    for a in areas:
        print(a.ljust(10) + "".join(str(counts[a][k]).rjust(7) for k in KINDS))
    total = collections.Counter()
    for a in areas:
        total.update(counts[a])
    print("total".ljust(10) + "".join(str(total[k]).rjust(7) for k in KINDS))
    if args.zero and any(total[k] for k in GUARD):
        print("NOT ZERO: " + ", ".join(f"{k}={total[k]}" for k in GUARD if total[k]))
        sys.exit(1)


if __name__ == "__main__":
    main()
