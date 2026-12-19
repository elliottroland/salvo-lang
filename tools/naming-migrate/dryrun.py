#!/usr/bin/env python3
"""The dry run of the naming migration tool over the repository (nothing is applied).

    python3 tools/naming-migrate/dryrun.py WORKDIR [AREAS [GROUPS]]

Runs the tool with `--out` per area into WORKDIR/<area>/ (the rewritten files only), keeps
each run's report in WORKDIR/<area>.txt, and writes one unified diff per area into
WORKDIR/diffs/. The areas are lib/, examples/, modules/, the crates' test data and sources
(Salvo files, and the Salvo inside Rust strings), and the Markdown and spec files.
"""
import os
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "target", "debug", "naming-migrate")

AREAS = [
    ("lib", ["lib"], []),
    ("examples", ["examples"], []),
    ("modules", ["modules"], []),
    ("crates", ["crates"], ["--rust"]),
    ("docs", ["docs", "README.md", "LANGUAGE_SPEC.md", "BACKEND_SPEC.kotlin.md", "BACKEND_SPEC.rust.md", "TOUR.md", "COMPLETED.md", "ROADMAP.md", "TESTS.md"], []),
]


def main():
    work = os.path.abspath(sys.argv[1])
    os.makedirs(os.path.join(work, "diffs"), exist_ok=True)
    table = os.path.join(work, "table.json")
    subprocess.run([sys.executable, os.path.join(ROOT, "tools", "naming-table.py"), "--json", table], check=True)
    only = sys.argv[2].split(",") if len(sys.argv) > 2 and sys.argv[2] != "-" else None
    groups = ["--only", sys.argv[3]] if len(sys.argv) > 3 else []
    for name, paths, extra in AREAS:
        if only and name not in only:
            continue
        started = time.time()
        diff_path = os.path.join(work, "diffs", name + ".diff")
        with open(os.path.join(work, name + ".txt"), "w") as report, open(diff_path, "w") as diff:
            for p in paths:
                src = os.path.join(ROOT, p)
                if not os.path.exists(src):
                    continue
                out = os.path.join(work, name, p.replace("/", "_"))
                report.write("== %s\n" % p)
                report.flush()
                subprocess.run([TOOL, "--table", table, "--out", out] + groups + extra + [src], cwd=ROOT, stdout=report, stderr=subprocess.STDOUT)
                for dirpath, _, files in os.walk(out):
                    for f in sorted(files):
                        new = os.path.join(dirpath, f)
                        if new.endswith(".attempt"):
                            continue
                        rel = os.path.relpath(new, out)
                        old = src if os.path.isfile(src) else os.path.join(src, rel)
                        if os.path.isfile(old):
                            label = os.path.relpath(old, ROOT)
                            r = subprocess.run(["diff", "-u", "--label", "a/" + label, "--label", "b/" + label, old, new], stdout=subprocess.PIPE, text=True)
                            diff.write(r.stdout)
        print("%-9s %4.0f s  %s" % (name, time.time() - started, diff_path))


if __name__ == "__main__":
    main()
