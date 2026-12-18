#!/usr/bin/env python3
"""Regenerate a fixture's `after/` from its `before/` with the tool, for review.

    python3 tools/naming-migrate/fixtures/regen.py CASE [GROUPS]

The result is a proposal: read the diff (`diff -r before after`) before committing it.
"""
import os
import shutil
import subprocess
import sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(os.path.dirname(os.path.dirname(here)))
case = sys.argv[1]
groups = sys.argv[2] if len(sys.argv) > 2 else None
base = os.path.join(here, case)
before, after = os.path.join(base, "before"), os.path.join(base, "after")
if os.path.exists(after):
    shutil.rmtree(after)
shutil.copytree(before, after)
cmd = [os.path.join(root, "target", "debug", "naming-migrate"), after, "--write", "--rust"]
if os.path.exists(os.path.join(base, "table.json")):
    cmd += ["--table", os.path.join(base, "table.json")]
if groups is None and os.path.exists(os.path.join(base, "groups")):
    groups = open(os.path.join(base, "groups")).read().strip()
if groups:
    cmd += ["--only", groups]
out = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True).stdout
print(out)
