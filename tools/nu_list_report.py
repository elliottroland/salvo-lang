#!/usr/bin/env python3
"""Turns the raw lines of the SALVO_NU_LIST hook (crates/salvo-core/src/nu_list.rs)
into the notes files of the named-unions build's package N0a.

    tools/nu_list_report.py --out notes --in cargo=tmp/nu/raw-cargo.tsv \
        --in modules:aws=tmp/nu/raw-aws.tsv --in examples:cli=tmp/nu/raw-cli.tsv

An input is `area[:program]=file`. The input `cargo` is the test suite: the
area of a line comes from its context (`check/`, `run/`, `emit-`, std, else
inline Rust sources). Any other area names a `salvo analyze` run of one
project. Writes NU-0-sites.txt, NU-0-ceilings.txt, NU-0-shadow.txt,
NU-0-nested.txt, NU-0-next.txt, NU-0-wire.txt, NU-0-claimuse.txt and
NU-0-summary.txt into --out.
"""
import argparse
import collections
import os
import sys

# The survey's row totals (notes/NU-survey.md section 1.1, non-declaration
# sites), by the row labels this script uses.
SURVEY = {
    "T?": 1224, "X|None": 31, "N?": 112, "T?var": 177, "paren?": 8,
    "Ok|Err": 370, "Ok|Err|None": 6, "Ok|End|Err": 11, "Ok|Err|third": 22,
    "Ok|Thrown": 5, "Ok|Errs": 38, "Emitted|Finished": 296, "literal": 31,
    "anon-held-unique": 82, "anon-ambiguous": 6, "anon-none": 693,
    "anon+None": 74, "named-arm": 190, "mut": 117, "proj": 60, "dep": 7,
    "fn": 30, "tagged": 34, "differ": 52, "tag+plain": 19, "tyvar": 79,
    "spread": 12,
}
SURVEY_DECL = {"auto": 207, "tagged": 8, "literal": 61, "leading-dot": 2, "optional-alias": 1}
AREAS = ["std", "modules", "examples", "check", "run", "corpus", "emit", "print", "docs", "demo", "inline", "std-docs"]
GENERAL_QUALIFIER = ("check/qualifiers/", "emit-rs/qualifiers/", "emit-kt/qualifiers/", "emit-rust/qualifiers/", "emit-kotlin/qualifiers/")
LEGACY_KINDS = {"Ok|Err|third", "Ok|Thrown", "Ok|Errs", "Ok|End|Err"}


DATA_PREFIXES = ("check/", "run/", "emit-")


def area_of(label_area, ctx, place):
    """The area a line belongs to, and its priority (lower wins a duplicate)."""
    if ctx == "std":
        return "std", 0
    if label_area == "cargo":
        if ctx.startswith("check/"):
            return "check", 0
        if ctx.startswith("run/examples/"):
            return "examples", 0
        if ctx.startswith("run/"):
            return "run", 0
        if ctx.startswith("emit-"):
            return "emit", 0
        file = place.rsplit(":", 2)[0]
        if file.startswith("std/") and "#" in file:
            return "std-docs", 2
        if "corpus" in ctx:
            return "corpus", 2
        if "example" in ctx:
            return "examples", 2
        if "doc" in ctx:
            return "docs", 2
        return "inline", 2
    return label_area, 1


def parse(args):
    """Rows (kind, area, program, place, rest), each program text once.

    The same text is read by several tests (the data files by the corpus and
    IR tests, the examples by a dozen): a line is identified by the hash of
    its file's text and its place, plus its program for the data areas
    (check, run, emit), whose near-duplicates the survey counts separately;
    among duplicates the data context wins, then a `salvo analyze` run.
    """
    best = {}
    for spec in args.inputs:
        label, path = spec.split("=", 1)
        label_area, _, program = label.partition(":")
        with open(path, encoding="utf-8", errors="replace") as fh:
            for raw in fh:
                f = raw.rstrip("\n").split("\t")
                if len(f) < 4:
                    continue
                kind, ctx, place, digest, rest = f[0], f[1], f[2], f[3], tuple(f[4:])
                a, prio = area_of(label_area, ctx, place)
                if a == "std" and label_area == "cargo" and any(i.startswith("std") for i in (x.split("=", 1)[0] for x in args.inputs)):
                    # The suite checks std's expanded text (stamps move its lines); the
                    # `salvo analyze` of lib/ reads it as written.
                    continue
                if a == "examples" and label_area == "cargo":
                    continue  # the tests read the examples' expanded text; `salvo analyze` reads them as written
                if a in ("std", "std-docs"):
                    # std's files are named `std/x.sv` when embedded, `x.sv` read from lib/.
                    place = place.replace("<std>/std/", "<std>/", 1)
                prog = "std" if a in ("std", "std-docs") else (ctx if label_area == "cargo" else (program or label_area))
                where = place.rsplit(":", 2)[1:]
                key = (kind, ctx if a in ("check", "run", "emit", "examples") and prio == 0 else "", digest, tuple(where), rest)
                if key not in best or prio < best[key][0]:
                    best[key] = (prio, (kind, a, prog, place, list(rest)))
    # A data program read again by another test (the IR, flow and codegen
    # tests walk every data file) is the data area's, not an inline source.
    data = {(k[0],) + k[2:] for k, (prio, _) in best.items() if prio == 0 and k[1]}
    # A named union's alias body is lowered like a written type (sometimes
    # before the hook marks it): the declaration's record wins.
    declared_at = {(k[2], k[3]) for k in best if k[0] == "DECL"}
    keep = []
    for k, (prio, row) in best.items():
        if k[0] == "SITE" and (k[2], k[3]) in declared_at:
            continue
        if not k[1] and prio != 0 and ((k[0],) + k[2:]) in data:
            continue
        keep.append(row)
    return keep


def site_row(rest):
    kind, flags, arms, ceiling = rest[0], rest[1], rest[2], rest[3]
    if kind == "anon":
        return {"unique": "anon-held-unique", "several": "anon-ambiguous"}.get(ceiling, "anon-none")
    return kind


def table(counts, rows_order, title, survey):
    out = [title, "%-20s" % "row" + "".join("%9s" % a for a in AREAS) + "%9s%9s%8s" % ("total", "survey", "diff")]
    grand = 0
    for r in rows_order:
        tot = sum(counts[(r, a)] for a in AREAS)
        grand += tot
        sv = survey.get(r)
        diff = "" if not sv else "%+.0f%%" % (100.0 * (tot - sv) / sv)
        out.append("%-20s" % r + "".join("%9d" % counts[(r, a)] for a in AREAS) + "%9d%9s%8s" % (tot, sv if sv is not None else "-", diff))
    out.append("%-20s" % "total" + "".join("%9d" % sum(counts[(r, a)] for r in rows_order) for a in AREAS) + "%9d" % grand)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default="notes")
    ap.add_argument("--in", dest="inputs", action="append", required=True)
    args = ap.parse_args()
    rows = parse(args)
    by_kind = collections.defaultdict(list)
    for r in rows:
        by_kind[r[0]].append(r)

    summary = []

    # ---- sites ----
    counts = collections.Counter()
    order = list(SURVEY) + ["is-set"]
    lines = []
    for kind, a, prog, place, rest in by_kind["SITE"]:
        row = site_row(rest)
        counts[(row, a)] += 1
        lines.append((a, prog, place, "SITE", row, rest[1], rest[2], rest[3], rest[4] if len(rest) > 4 else ""))
    for kind, a, prog, place, rest in by_kind["DECL"]:
        lines.append((a, prog, place, "DECL", rest[0], "", rest[1], rest[2], ""))
    dcounts = collections.Counter()
    for kind, a, prog, place, rest in by_kind["DECL"]:
        dcounts[(rest[0], a)] += 1
    lines.sort()
    for r in sorted({k[0] for k in counts if k[0] not in order}):
        order.append(r)
    st = table(counts, order, "== written union sites (not declarations) by area and kind; `survey` is notes/NU-survey.md 1.1 ==", SURVEY)
    dt = table(dcounts, list(SURVEY_DECL), "== declarations of named unions by area and kind; survey 2.1 ==", SURVEY_DECL)
    with open(os.path.join(args.out, "NU-0-sites.txt"), "w") as fh:
        fh.write("\n".join(st) + "\n\n" + "\n".join(dt) + "\n\n")
        fh.write("== lines: area, program, file:line:col, record, kind, flags, arms, ceiling, candidates ==\n")
        for l in lines:
            fh.write("\t".join(l) + "\n")
    summary += st + [""] + dt + [""]

    # ---- ceilings ----
    cc = collections.Counter()
    clines = []
    for kind, a, prog, place, rest in by_kind["SITE"]:
        row, flags, arms, ceiling, cands = rest[0], rest[1], rest[2], rest[3], rest[4] if len(rest) > 4 else ""
        if ceiling not in ("none", "unique", "several"):
            continue
        cc[(ceiling, a)] += 1
        clines.append((ceiling, a, prog, place, row, arms, cands))
    clines.sort(key=lambda l: ({"several": 0, "none": 1, "unique": 2}[l[0]],) + l[1:])
    ct = ["== written sets (two or more arms, or an `is` set) by ceiling class and area =="]
    ct.append("%-10s" % "class" + "".join("%9s" % a for a in AREAS) + "%9s" % "total")
    for c in ("unique", "several", "none"):
        ct.append("%-10s" % c + "".join("%9d" % cc[(c, a)] for a in AREAS) + "%9d" % sum(cc[(c, a)] for a in AREAS))
    several_progs = {(l[1], l[2]) for l in clines if l[0] == "several"}
    ct.append("programs with a set of several candidates: %d" % len(several_progs))
    with open(os.path.join(args.out, "NU-0-ceilings.txt"), "w") as fh:
        fh.write("\n".join(ct) + "\n\n== lines: class, area, program, file:line:col, kind, arms, candidates ==\n")
        for l in clines:
            fh.write("\t".join(l) + "\n")
    summary += ct + [""]

    # ---- shadow (j) ----
    sh = sorted({(a, prog, place, rest[0], rest[1], rest[2]) for k, a, prog, place, rest in by_kind["SHADOW"]})
    user = [s for s in sh if s[5] == "user"]
    names = collections.Counter(s[4] for s in user)
    with open(os.path.join(args.out, "NU-0-shadow.txt"), "w") as fh:
        fh.write("== (j) declarations named Result, Option, Some, Ok, Err, None, End or Timeout (U17) ==\n")
        fh.write("user declarations: %d  by name: %s\n" % (len(user), dict(names)))
        fh.write("std declarations: %d\n\n" % (len(sh) - len(user)))
        for s in sh:
            fh.write("\t".join(s) + "\n")
    summary += ["(j) user declarations of prelude names: %d %s; std: %d" % (len(user), dict(names), len(sh) - len(user)), ""]

    # ---- nested (k) ----
    nest = sorted({(a, prog, place, *rest) for k, a, prog, place, rest in by_kind["NESTED"]})
    progs = {(n[0], n[1]) for n in nest}
    howc = collections.Counter(n[3] for n in nest)
    byarea = collections.Counter(n[0] for n in nest)
    with open(os.path.join(args.out, "NU-0-nested.txt"), "w") as fh:
        fh.write("== (k) instantiations of a `T?` at an optional T ==\n")
        fh.write("records: %d in %d programs; by form: %s; by area: %s\n\n" % (len(nest), len(progs), dict(howc), dict(byarea)))
        for n in nest:
            fh.write("\t".join(n) + "\n")
    summary += ["(k) nested-optional records: %d in %d programs; by form %s; by area %s" % (len(nest), len(progs), dict(howc), dict(byarea)), ""]

    # ---- next (l) ----
    nx = sorted({(a, prog, place, *rest) for k, a, prog, place, rest in by_kind["NEXT"]})
    uses = [n for n in nx if n[4] == "uses-std"]
    nprogs = {(n[0], n[1]) for n in uses}
    with open(os.path.join(args.out, "NU-0-next.txt"), "w") as fh:
        fh.write("== (l) direct `next(` calls in test data and examples (not std) ==\n")
        fh.write("calls: %d; in programs that declare no `fn next` of their own (the std iterator's): %d calls in %d programs\n\n" % (len(nx), len(uses), len(nprogs)))
        for n in nx:
            fh.write("\t".join(n) + "\n")
    summary += ["(l) `next(` calls: %d, of std iterators (no own `fn next` in the program): %d in %d programs" % (len(nx), len(uses), len(nprogs)), ""]

    # ---- wire (m) ----
    written = collections.defaultdict(list)
    for k, a, prog, place, rest in by_kind["SITE"]:
        if rest[3] in ("none", "unique", "several"):
            arms = frozenset(x.strip() for x in rest[2].split(" | ") if x.strip() != "None")
            written[(a, prog)].append(arms)
    wl = []
    wc = collections.Counter()
    for k, a, prog, place, rest in by_kind["WIRE"]:
        position, fn, role, kind, held, text = rest
        arms = frozenset(x.strip() for x in text.split(" | ") if x.strip() != "None")
        if kind == "literal":
            cls = "literal-subset"
        elif held == "strict-in-declared" or any(arms < other for other in written[(a, prog)]):
            cls = "strict-subset"
        else:
            cls = "maximal"
        wl.append((cls, a, prog, place, position, fn, role, text))
        wc[(cls, a)] += 1
    wl.sort()
    wt = ["== (m) written sets in wire or host positions by class and area =="]
    wt.append("%-16s" % "class" + "".join("%9s" % a for a in AREAS) + "%9s" % "total")
    for c in ("literal-subset", "strict-subset", "maximal"):
        wt.append("%-16s" % c + "".join("%9d" % wc[(c, a)] for a in AREAS) + "%9d" % sum(wc[(c, a)] for a in AREAS))
    with open(os.path.join(args.out, "NU-0-wire.txt"), "w") as fh:
        fh.write("\n".join(wt) + "\n\n== lines: class, area, program, file:line:col, position, fn, role, set ==\n")
        for l in wl:
            fh.write("\t".join(l) + "\n")
    summary += wt + [""]

    # ---- claim uses (n) ----
    legacy = collections.defaultdict(bool)
    for k, a, prog, place, rest in by_kind["SITE"]:
        if rest[0] in LEGACY_KINDS:
            legacy[(a, prog)] = True
    for k, a, prog, place, rest in by_kind["USE"]:
        if rest[0] in ("Errs", "errs(", "Thrown"):
            legacy[(a, prog)] = True
    cl = []
    clc = collections.Counter()
    for k, a, prog, place, rest in by_kind["CLAIM"]:
        form = rest[0]
        if a == "std":
            cls = "std"
        elif prog.startswith(GENERAL_QUALIFIER) or "qualifiers" in prog.split("#")[0].split("/")[-1] or a in ("docs",):
            cls = "general-qualifier"
        elif legacy[(a, prog)] or form in ("is Thrown", "-+Thrown", "Thrown annotation", "thrown("):
            cls = "legacy-shape"
        else:
            cls = "result-bound"
        cl.append((cls, a, prog, place, form))
        clc[(cls, form)] += 1
    cl.sort()
    forms = sorted({f for (_, f) in clc})
    ctab = ["== (n) claim uses by class and form (class is a program-level reading: see the notes) =="]
    ctab.append("%-20s" % "class" + "".join("%15s" % f for f in forms) + "%8s" % "total")
    for c in ("result-bound", "legacy-shape", "general-qualifier", "std"):
        ctab.append("%-20s" % c + "".join("%15d" % clc[(c, f)] for f in forms) + "%8d" % sum(clc[(c, f)] for f in forms))
    with open(os.path.join(args.out, "NU-0-claimuse.txt"), "w") as fh:
        fh.write("\n".join(ctab) + "\n\n== lines: class, area, program, file:line:col, form ==\n")
        for l in cl:
            fh.write("\t".join(l) + "\n")
    summary += ctab + [""]

    # ---- uses of the protocol names ----
    uc = collections.Counter()
    ul = set()
    for k, a, prog, place, rest in by_kind["USE"]:
        ul.add((a, prog, place.rsplit(":", 1)[0], rest[0]))
    for a, prog, line, tok in ul:
        uc[(tok, a)] += 1
    toks = sorted({t for (t, _) in uc})
    ut = ["== lines holding each protocol name, by area (survey section 3 counts lines) =="]
    ut.append("%-12s" % "token" + "".join("%9s" % a for a in AREAS))
    for t in toks:
        ut.append("%-12s" % t + "".join("%9d" % uc[(t, a)] for a in AREAS))
    summary += ut + [""]

    with open(os.path.join(args.out, "NU-0-summary.txt"), "w") as fh:
        fh.write("\n".join(summary) + "\n")
    print("\n".join(summary))


if __name__ == "__main__":
    sys.exit(main())
