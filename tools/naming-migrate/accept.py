#!/usr/bin/env python3
"""Acceptance runs of the naming migration tool, on copies (never on the tree).

    python3 tools/naming-migrate/accept.py lib WORKDIR [GROUPS]
        copy lib/, run the tool over the copy, `salvo analyze` the copy
    python3 tools/naming-migrate/accept.py examples WORKDIR [GROUPS]
        copy examples/, run the tool, compile and run every example on both
        backends and compare with expected.txt
    python3 tools/naming-migrate/accept.py idempotent WORKDIR [TABLE|-] [GROUPS]
        run the tool a second time over WORKDIR (with the groups of the first run) and report what it would still change
"""
import os
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "target", "debug", "naming-migrate")
SALVO = os.path.join(ROOT, "target", "debug", "salvo")


def run(cmd, cwd=None, out=None, merge=True):
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT if merge else subprocess.PIPE, text=True)
    if out:
        with open(out, "w") as fh:
            fh.write(p.stdout)
    return p.returncode, p.stdout


def fresh(work):
    if os.path.exists(work):
        shutil.rmtree(work)
    os.makedirs(work)


def table(work):
    path = os.path.join(work, "table.json")
    run([sys.executable, os.path.join(ROOT, "tools", "naming-table.py"), "--json", path])
    return path


def summary(text):
    return "\n".join(l for l in text.splitlines() if not l.startswith("NOTE"))


# What P6a adds beside the old type-named heads, as declarations only (bodies are
# `unreachable!()`): enough for the rewritten callers of the constructors to check.
SHIMS = {
    "std/core/list.sv": """
export fn List.empty<T canbe linear>() [] -> List<T> { return unreachable!() }
export fn List.new<T canbe linear>(first: T, ...rest: Array<T>) [] -> NonEmpty List<T> => !first, !rest { return unreachable!() }
export fn List.mut<T canbe linear>(...elems: Array<T>) [] -> Mut List<T> => !elems { return unreachable!() }
""",
    "std/core/map.sv": """
export fn Map.empty<K !canbe Mut, V canbe linear>(?Hashed<K>) [] -> Map<K, V>(?hash, ?eq) { return unreachable!() }
export fn Map.new<K !canbe Mut, V canbe linear>(...entries: Array<(K, V)>, ?Hashed<K>) [] -> Map<K, V>(?hash, ?eq) => !entries { return unreachable!() }
export fn Map.mut<K !canbe Mut, V canbe linear>(...entries: Array<(K, V)>, ?Hashed<K>) [] -> Mut Map<K, V>(?hash, ?eq) => !entries { return unreachable!() }
""",
    "std/core/set.sv": """
export fn Set.empty<T !canbe Mut>(?Hashed<T>) [] -> Set<T>(?hash, ?eq) { return unreachable!() }
export fn Set.new<T !canbe Mut>(...elems: Array<T>, ?Hashed<T>) [] -> Set<T>(?hash, ?eq) => !elems { return unreachable!() }
export fn Set.mut<T !canbe Mut>(...elems: Array<T>, ?Hashed<T>) [] -> Mut Set<T>(?hash, ?eq) => !elems { return unreachable!() }
""",
    "std/core/sorted.sv": """
export fn SortedSet.empty<T !canbe Mut>(?Ordered<T>) [] -> SortedSet<T>(?cmp) { return unreachable!() }
export fn SortedSet.new<T !canbe Mut>(...elems: Array<T>, ?Ordered<T>) [] -> SortedSet<T>(?cmp) => !elems { return unreachable!() }
export fn SortedSet.mut<T !canbe Mut>(...elems: Array<T>, ?Ordered<T>) [] -> Mut SortedSet<T>(?cmp) => !elems { return unreachable!() }
export fn SortedMap.empty<K !canbe Mut, V>(?Ordered<K>) [] -> SortedMap<K, V>(?cmp) { return unreachable!() }
export fn SortedMap.new<K !canbe Mut, V>(...entries: Array<(K, V)>, ?Ordered<K>) [] -> SortedMap<K, V>(?cmp) => !entries { return unreachable!() }
export fn SortedMap.mut<K !canbe Mut, V>(...entries: Array<(K, V)>, ?Ordered<K>) [] -> Mut SortedMap<K, V>(?cmp) => !entries { return unreachable!() }
""",
    "std/core/string.sv": """
export fn Str.mut(...parts: Array<Str>) [] -> Mut Str => parts { return unreachable!() }
""",
    "std/core/deque.sv": """
export fn Deque.empty<T canbe linear>() [] -> Deque<T> { return unreachable!() }
export fn Deque.new<T canbe linear>(first: T, ...rest: Array<T>) [] -> +NonEmpty Deque<T> => !first, !rest { return unreachable!() }
export fn Deque.mut<T canbe linear>(...elems: Array<T>) [] -> Mut Deque<T> => !elems { return unreachable!() }
""",
    "std/heap.sv": """
export fn Heap.empty<T>(?Ordered<T>) -> +Heap<T>(?cmp) Mut List<T> { return unreachable!() }
export fn Heap.new<T>(first: T, ...elems: Array<T>, ?Ordered<T>) -> Heap<T>(?cmp) NonEmpty Mut List<T> => !first, !elems { return unreachable!() }
""",
}


def shim(libdir):
    for rel, text in SHIMS.items():
        path = os.path.join(libdir, rel)
        with open(path, "a") as fh:
            fh.write("\n" + text)


def lib(work, groups):
    fresh(work)
    shutil.copytree(os.path.join(ROOT, "lib"), os.path.join(work, "lib"))
    rc, out = run([TOOL, os.path.join(work, "lib"), "--table", table(work), "--only", groups, "--write"], out=os.path.join(work, "run.txt"))
    print(summary(out))
    if "ctors" in groups or groups == "all":
        shim(os.path.join(work, "lib"))
    rc, out = run([SALVO, "analyze"], cwd=os.path.join(work, "lib"))
    print(out[-3000:])
    print("analyze exit", rc)
    return rc


def examples(work, groups):
    fresh(work)
    dst = os.path.join(work, "examples")
    shutil.copytree(os.path.join(ROOT, "examples"), dst)
    rc, out = run([TOOL, dst, "--table", table(work), "--only", groups, "--write"], out=os.path.join(work, "run.txt"))
    print(summary(out))
    bad = 0
    only = os.environ.get("ONLY", "").split(",") if os.environ.get("ONLY") else None
    for name in sorted(os.listdir(dst)):
        if only and name not in only:
            continue
        ex = os.path.join(dst, name)
        expected = os.path.join(ex, "expected.txt")
        if not os.path.isfile(expected):
            continue
        want = open(expected).read()
        for backend in ("rust", "kotlin"):
            target = os.path.join(work, "out-%s-%s" % (name, backend))
            rc, out = run([SALVO, "run", "--backend", backend, "--src", os.path.join(ex, "salvo")], cwd=ex, merge=False)
            ok = rc == 0 and out == want
            print("%-24s %-7s %s" % (name, backend, "ok" if ok else "FAIL"))
            if not ok:
                bad += 1
                print(out[-1500:])
    print("failures:", bad)
    return bad


def examples_after(work, groups):
    """Run the tool (all rules) over copies of lib/ and examples/, then analyze each example over the rewritten std."""
    fresh(work)
    libdir = os.path.join(work, "modules", "std")
    shutil.copytree(os.path.join(ROOT, "lib"), libdir)
    tpath = table(work)
    run([TOOL, libdir, "--table", tpath, "--only", groups, "--write"], out=os.path.join(work, "run-lib.txt"))
    if "ctors" in groups or groups == "all":
        shim(libdir)
    dst = os.path.join(work, "examples")
    shutil.copytree(os.path.join(ROOT, "examples"), dst)
    rc, out = run([TOOL, dst, "--table", tpath, "--only", groups, "--write"], out=os.path.join(work, "run-examples.txt"))
    print(summary(out))
    bad = 0
    for name in sorted(os.listdir(dst)):
        ex = os.path.join(dst, name)
        manifest = os.path.join(ex, "salvo.toml")
        if not os.path.isfile(manifest):
            continue
        text = open(manifest).read()
        if "[dependencies]" in text or "modules" in text:
            print("%-24s skipped (declares dependencies)" % name)
            continue
        text = text.replace("[build]\n", '[build]\nmodules = "%s"\n' % os.path.join(work, "modules"), 1) + '\n[dependencies]\nstd = "0.1.0"\n'
        open(manifest, "w").write(text)
        rc, out = run([SALVO, "analyze"], cwd=ex)
        errs = [l for l in out.splitlines() if l.startswith("error") and "/modules/std/" not in l]
        std_errs = [l for l in out.splitlines() if l.startswith("error") and "/modules/std/" in l]
        print("%-24s %s (std itself: %d errors)" % (name, "clean" if not errs else "%d errors" % len(errs), len(std_errs)))
        for l in errs[:6]:
            print("   ", l[:300])
        bad += bool(errs)
    print("examples with errors of their own:", bad)
    return bad


def idempotent(work, tbl=None, groups=None):
    cmd = [TOOL, work, "--out", work.rstrip("/") + "-second-pass"]
    if tbl:
        cmd += ["--table", tbl]
    if groups:
        cmd += ["--only", groups]
    rc, out = run(cmd)
    changed = [l for l in out.splitlines() if l[:6].strip().isdigit()]
    print("second pass:", "empty" if not changed else "\n".join(changed))
    return 1 if changed else 0


if __name__ == "__main__":
    what, work = sys.argv[1], os.path.abspath(sys.argv[2])
    groups = sys.argv[3] if len(sys.argv) > 3 and what != "idempotent" else "paths,selectors,renames"
    if what == "lib":
        sys.exit(lib(work, groups))
    if what == "examples":
        sys.exit(examples(work, groups))
    if what == "examples-after":
        sys.exit(examples_after(work, groups))
    if what == "idempotent":
        sys.exit(idempotent(work, sys.argv[3] if len(sys.argv) > 3 and sys.argv[3] != "-" else None, sys.argv[4] if len(sys.argv) > 4 else None))
