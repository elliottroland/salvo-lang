#!/usr/bin/env python3
"""Compares what two compilers generate, to prove a change left it byte-identical.

A green suite does not prove that: a change can emit different code the tests
happen not to notice. This builds the compiler at a base commit, compiles every
run-data case (crates/salvo-cli/tests/run/*/*.sv, on each backend the case
names) and every example under examples/ with it and with the current tree's
compiler, and diffs the generated trees. It also diffs
`salvo dump --phase generate-ir --all` for lib/ (each compiler over its own tree's std
source, so a std edit shows) and for each example.

    tools/compare-generated.py BASE            # BASE: a commit, e.g. HEAD
    tools/compare-generated.py BASE -j 8       # parallel jobs (default: cores)
    tools/compare-generated.py BASE --only actors,types   # run-data areas (or `examples`)
    tools/compare-generated.py BASE --show 5   # print the first lines of the first 5 diffs

The base compiler is built in a `git worktree` at target/cmp-wt (removed
afterwards) with its own CARGO_TARGET_DIR, target/cmp-base-target (kept, so a
second run only rebuilds what changed; delete it by hand to reclaim the disk).
The current compiler is `cargo build`'s target/debug/salvo. Work files go under
target/cmp-work. Exit status is 1 when anything differs.
"""
import argparse
import concurrent.futures as cf
import difflib
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "cmp-work"
WT = ROOT / "target" / "cmp-wt"
BASE_TARGET = ROOT / "target" / "cmp-base-target"
BACKENDS = ["rust", "kotlin"]


def sh(cmd, cwd=None, env=None, check=True):
    r = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    if check and r.returncode != 0:
        sys.exit(f"{' '.join(map(str, cmd))} failed:\n{r.stdout}\n{r.stderr}")
    return r


def build_base(commit):
    if WT.exists():
        sh(["git", "worktree", "remove", "--force", str(WT)], cwd=ROOT, check=False)
    sh(["git", "worktree", "add", "--detach", str(WT), commit], cwd=ROOT)
    env = dict(os.environ, CARGO_TARGET_DIR=str(BASE_TARGET))
    print(f"building the base compiler at {commit} ...", flush=True)
    sh(["cargo", "build", "-q", "-p", "salvo-cli"], cwd=WT, env=env)
    return BASE_TARGET / "debug" / "salvo"


def parse_run_file(text):
    """Splits a run-data file into (name, backends, files); the same markers as salvo_testkit::run."""
    cases, cur = [], None
    for line in text.splitlines(keepends=True):
        t = line.strip()
        if t.startswith("//---"):
            cur = {"name": t[5:].strip(), "backends": list(BACKENDS), "files": [["main.sv", ""]]}
            cases.append(cur)
            continue
        if cur is None:
            continue
        if t.startswith("// FILE:"):
            cur["files"].append([t[8:].strip(), ""])
            continue
        if t.startswith("// BACKENDS:"):
            cur["backends"] = [b for b in t[12:].split() if b in BACKENDS]
        cur["files"][-1][1] += line
    return cases


def run_data_jobs(only):
    jobs = []
    root = ROOT / "crates/salvo-cli/tests/run"
    for area in sorted(p for p in root.iterdir() if p.is_dir()):
        if only and area.name not in only:
            continue
        for f in sorted(area.glob("*.sv")):
            for i, case in enumerate(parse_run_file(f.read_text())):
                # The index keeps cases that share a name apart.
                label = f"run/{area.name}/{f.stem}#{i}-{case['name']}"
                jobs.append(("case", label, case))
    return jobs


def example_jobs(only):
    if only and "examples" not in only:
        return []
    return [("example", f"example/{p.name}", p) for p in sorted((ROOT / "examples").iterdir())
            if (p / "salvo.toml").exists()]


def compile_one(salvo, backend, src, cwd, target):
    r = sh([str(salvo), "compile", "--backend", backend, *src, "--target", str(target)], cwd=cwd, check=False)
    return r.returncode, (r.stdout + r.stderr)


def do_job(job, salvo, side):
    kind, label, data = job
    safe = label.replace("/", "__").replace("#", "_")
    base = WORK / side / safe
    shutil.rmtree(base, ignore_errors=True)
    results = {}
    if kind == "case":
        src = base / "src"
        for name, content in data["files"]:
            p = src / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(content)
        project = any(n == "salvo.toml" for n, _ in data["files"])
        for b in data["backends"]:
            out = base / b
            args = [] if project else ["--src", str(src)]
            code, msg = compile_one(salvo, b, args, src if project else base, out)
            results[b] = (code, msg.replace(str(base), "<w>"), out)
    else:
        src = base / "src"
        shutil.copytree(data, src, ignore=shutil.ignore_patterns("rust", "kotlin", "target", "build"))
        for b in BACKENDS:
            out = base / b
            code, msg = compile_one(salvo, b, [], src, out)
            results[b] = (code, msg.replace(str(base), "<w>"), out)
        ir = sh([str(salvo), "dump", "--phase", "generate-ir", "--all"], cwd=src, check=False)
        results["ir"] = (ir.returncode, ir.stdout + ir.stderr, None)
    return label, results


def tree(path):
    out = {}
    if path and path.exists():
        for f in sorted(path.rglob("*")):
            if f.is_file():
                out[str(f.relative_to(path))] = f.read_bytes()
    return out


def differ(a, b):
    """The kinds of difference between two results of one case, as report lines."""
    lines = []
    for key in sorted(set(a) | set(b)):
        if key not in a or key not in b:
            lines.append(f"{key}: only one compiler produced it")
            continue
        (ca, ma, pa), (cb, mb, pb) = a[key], b[key]
        if key == "ir":
            if ma != mb:
                lines.append("ir: the IR dump differs\n" + "".join(
                    list(difflib.unified_diff(ma.splitlines(True), mb.splitlines(True), "base", "new", n=0))[:40]))
            continue
        if ca != cb or ma != mb:
            lines.append(f"{key}: compile result differs (exit {ca} vs {cb})\n"
                         + "".join(list(difflib.unified_diff(ma.splitlines(True), mb.splitlines(True), "base", "new", n=0))[:20]))
        ta, tb = tree(pa), tree(pb)
        for rel in sorted(set(ta) | set(tb)):
            if ta.get(rel) != tb.get(rel):
                if rel not in ta or rel not in tb:
                    lines.append(f"{key}/{rel}: only {'new' if rel not in ta else 'base'} has it")
                else:
                    d = difflib.unified_diff(ta[rel].decode(errors="replace").splitlines(True),
                                             tb[rel].decode(errors="replace").splitlines(True), "base", "new", n=0)
                    lines.append(f"{key}/{rel} differs\n" + "".join(list(d)[:30]))
    return lines


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("base")
    ap.add_argument("-j", type=int, default=os.cpu_count() or 4)
    ap.add_argument("--only", default="")
    ap.add_argument("--show", type=int, default=3)
    args = ap.parse_args()
    only = {s for s in args.only.split(",") if s}

    try:
        base_salvo = build_base(args.base)
        print("building the current compiler ...", flush=True)
        sh(["cargo", "build", "-q", "-p", "salvo-cli"], cwd=ROOT)
        new_salvo = ROOT / "target" / "debug" / "salvo"
        shutil.rmtree(WORK, ignore_errors=True)
        jobs = run_data_jobs(only) + example_jobs(only)
        print(f"comparing {len(jobs)} programs on both backends ...", flush=True)
        diffs = []
        with cf.ThreadPoolExecutor(args.j) as ex:
            futs = {}
            for job in jobs:
                futs[ex.submit(do_job, job, base_salvo, "base")] = (job, "base")
                futs[ex.submit(do_job, job, new_salvo, "new")] = (job, "new")
            got = {}
            for f in cf.as_completed(futs):
                label, res = f.result()
                got.setdefault(label, {})[futs[f][1]] = res
        for job in jobs:
            label = job[1]
            d = differ(got[label]["base"], got[label]["new"])
            if d:
                diffs.append((label, d))
        # lib/'s IR, once: each compiler over its own tree's std source.
        a = sh([str(base_salvo), "dump", "--phase", "generate-ir", "--all"], cwd=WT / "lib", check=False)
        b = sh([str(new_salvo), "dump", "--phase", "generate-ir", "--all"], cwd=ROOT / "lib", check=False)
        if a.stdout != b.stdout:
            diffs.append(("lib IR", ["ir: the IR dump of lib/ differs\n" + "".join(
                list(difflib.unified_diff(a.stdout.splitlines(True), b.stdout.splitlines(True), "base", "new", n=0))[:60])]))
        print(f"\n{len(jobs)} programs, {len(diffs)} differing")
        for label, d in diffs:
            print(f"  DIFF {label}: " + "; ".join(x.splitlines()[0] for x in d[:3]))
        for label, d in diffs[: args.show]:
            print(f"\n=== {label}")
            for x in d[:3]:
                print(x)
        return 1 if diffs else 0
    finally:
        sh(["git", "worktree", "remove", "--force", str(WT)], cwd=ROOT, check=False)
        sh(["git", "worktree", "prune"], cwd=ROOT, check=False)


if __name__ == "__main__":
    sys.exit(main())
