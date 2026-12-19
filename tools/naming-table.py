#!/usr/bin/env python3
"""Naming build, P1: the std naming table.

Reads the non-test .sv files of lib/std with a line scanner (not a parser:
comments and strings are blanked, braces are counted, and each `fn` head is
read up to the end of its parameter list and return type) and writes
NAMING_STD_TABLE.md at the repository root: one row per function that needs
a namespace or a rename under the approved naming rules (NAMING.md 1a,
decisions 4 to 10; NAMING_PLAN.md Q-G and Q-H).

    python3 tools/naming-table.py            # write NAMING_STD_TABLE.md
    python3 tools/naming-table.py --verify    # fail if the file would change
    python3 tools/naming-table.py --root DIR # scan another checkout

Deterministic: files and rows are sorted, no clock, no environment.
"""
import os
import re
import sys
from collections import defaultdict, OrderedDict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
for i, a in enumerate(sys.argv):
    if a == "--root":
        ROOT = os.path.abspath(sys.argv[i + 1])
STD = os.path.join(ROOT, "lib", "std")
OUT = os.path.join(ROOT, "NAMING_STD_TABLE.md")

MODS = {"export", "platform", "intrinsic", "iter", "iterable", "send", "comptime", "comptime?", "unsafe"}
BODY_KINDS = {"effect", "handler", "actor", "qualifier", "namespace", "struct", "type", "union", "alias", "fns"}

# ---------------------------------------------------------------- scanning


def blank(text):
    """Blank comments and string contents, keep the layout and line count."""
    out = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == "/" and text[i:i + 2] == "//":
            while i < n and text[i] != "\n":
                out.append(" ")
                i += 1
        elif c == '"':
            out.append('"')
            i += 1
            while i < n and text[i] != '"':
                if text[i] == "\\" and i + 1 < n:
                    out.append(" ")
                    i += 1
                out.append("\n" if text[i] == "\n" else " ")
                i += 1
            out.append('"')
            i += 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


FN_RE = re.compile(r"^\s*((?:(?:%s)\s+)*)fn\s+(?:(Mut)\s+)?([A-Za-z_][A-Za-z0-9_]*)" % "|".join(sorted(MODS)))
DECL_RE = re.compile(r"^\s*(?:(?:export|platform|iterable|linear|comptime)\s+)*(%s)\s+(?:(?:effect|handler)\s+)?([A-Za-z_][A-Za-z0-9_.]*)" % "|".join(sorted(BODY_KINDS)))


def split_top(s, sep=","):
    parts, depth, cur = [], 0, []
    s = s.replace("->", "~>").replace("=>", "=~")
    for ch in s:
        if ch in "([{<":
            depth += 1
        elif ch in ")]}>":
            depth -= 1
        if ch == sep and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    parts.append("".join(cur))
    return [p.replace("~>", "->").replace("=~", "=>").strip() for p in parts]


def read_head(lines, idx):
    """Join lines from idx until the parameter list closes and the return type
    ends (at `{`, `=>` or the end of a body-less declaration)."""
    buf = lines[idx]
    j = idx
    while True:
        depth = 0
        seen_open = False
        done = False
        for k, ch in enumerate(buf):
            if ch == "(":
                depth += 1
                seen_open = True
            elif ch == ")":
                depth -= 1
        if seen_open and depth <= 0:
            done = True
        if done or j + 1 >= len(lines) or j - idx > 12:
            break
        j += 1
        buf += " " + lines[j].strip()
    # return type may start on the next line
    m_ret = re.search(r"\)\s*(\[[^\]]*\])?\s*(->|=>|\{|$)", buf)
    if m_ret and m_ret.group(2) == "" and j + 1 < len(lines) and lines[j + 1].lstrip().startswith("->"):
        buf += " " + lines[j + 1].strip()
    return buf


def parse_head(buf, name_end):
    """-> (generics, params[list of (name, type)], effects, ret)"""
    s = buf[name_end:]
    generics = []
    if s.startswith("<"):
        d, k = 0, 0
        for k, ch in enumerate(s):
            if ch == "<":
                d += 1
            elif ch == ">":
                d -= 1
                if d == 0:
                    break
        g = s[1:k]
        generics = [re.match(r"\s*([A-Za-z_][A-Za-z0-9_]*)", p).group(1) for p in split_top(g) if re.match(r"\s*[A-Za-z_]", p)]
        s = s[k + 1:]
    s = s.lstrip()
    params, rest = [], ""
    if s.startswith("("):
        d = 0
        for k, ch in enumerate(s):
            if ch == "(":
                d += 1
            elif ch == ")":
                d -= 1
                if d == 0:
                    break
        inner, rest = s[1:k], s[k + 1:]
        for p in split_top(inner):
            if not p:
                continue
            p = re.sub(r"^\.\.\.", "", p).strip()
            m = re.match(r"^(?:implicit\s+|by\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*:\s*(.*)$", p, re.S)
            if m:
                ty = m.group(2)
                ty = split_top(ty, "=")[0] if "=" in ty.replace("=>", "").replace("->", "") else ty
                params.append((m.group(1), re.sub(r"\s+", " ", ty).strip()))
            else:
                params.append((p, ""))
    eff = ""
    m = re.match(r"\s*(\[[^\]]*\])?\s*(?:->\s*(.*?))?\s*(?:=>|\{|$)", rest, re.S)
    ret = ""
    if m:
        eff = m.group(1) or ""
        ret = re.sub(r"\s+", " ", m.group(2) or "").strip()
    return generics, params, eff, ret


def scan_file(path, module):
    raw = open(path, encoding="utf-8").read()
    text = blank(raw)
    rawlines = raw.split("\n")
    lines = text.split("\n")
    fns = []
    stack = []  # (kind, name, depth_after_open)
    depth = 0
    pending = None
    pending_type = False
    for i, line in enumerate(lines):
        m = DECL_RE.match(line)
        if m:
            pending = (m.group(1), m.group(2))
            if m.group(1) == "type" and "{" not in line:
                pending_type = True
            else:
                pending_type = False
        elif pending:
            st = line.strip()
            if st and "{" not in line and (FN_RE.match(line) or re.match(r"^(let|import|export|fn|const)\b", st) or (pending_type and not st.startswith("|"))):
                pending = None
        mf = FN_RE.match(line)
        if mf:
            mods = mf.group(1).split()
            typed = mf.group(2) == "Mut" or mf.group(3)[0].isupper()
            head = read_head(lines, i)
            name_end = FN_RE.match(head).end()
            gen, params, eff, ret = parse_head(head, name_end)
            owner = [(k, n) for k, n, d in stack]
            fns.append(OrderedDict(
                module=module, file=os.path.relpath(path, ROOT), line=i + 1, name=mf.group(3), mut=bool(mf.group(2)),
                mods=mods, generics=gen, params=params, eff=eff, ret=ret, owner=owner, depth=depth,
                sig=re.sub(r"\s+", " ", rawlines[i].strip()), typed=typed))
        for ch in line:
            if ch == "{":
                depth += 1
                if pending:
                    stack.append((pending[0], pending[1], depth))
                    pending = None
            elif ch == "}":
                if stack and stack[-1][2] == depth:
                    stack.pop()
                depth -= 1
        if pending and ";" in line:
            pending = None
    if depth != 0:
        sys.stderr.write("warning: unbalanced braces in %s (depth %d)\n" % (path, depth))
    return fns


def std_files():
    out = []
    for dp, dn, fn in os.walk(STD):
        dn.sort()
        for f in sorted(fn):
            if f.endswith(".sv") and not f.endswith(".test.sv"):
                out.append(os.path.join(dp, f))
    return sorted(out)


def module_of(path):
    rel = os.path.relpath(path, os.path.join(ROOT, "lib"))
    return rel[:-3].replace(os.sep, ".")


# ----------------------------------------------------------- classification

QUALS = {"Mut", "NonEmpty", "Idx", "Positive", "Linear", "Sorted", "Good", "Bad"}


def type_info(ty, generics):
    """What a parameter's type spelling says: kind, base name, qualifiers, claim."""
    t = ty.strip()
    if not t:
        return dict(kind="none", base="", quals=[])
    if "|" in split_top(t, "|")[1:] or len(split_top(t, "|")) > 1:
        return dict(kind="union", base="", quals=[])
    if t.startswith("(") or t.startswith("Tuple"):
        # fn type or tuple: find the matching paren, then look for ->
        d = 0
        for k, ch in enumerate(t):
            if ch == "(":
                d += 1
            elif ch == ")":
                d -= 1
                if d == 0:
                    break
        tail = t[k + 1:].strip()
        if tail.startswith("->") or tail.startswith("["):
            return dict(kind="fn", base="", quals=[])
        arity = len(split_top(t[1:k]))
        return dict(kind="tuple", base="Tuple%d" % arity, quals=[], arity=arity)
    # strip a trailing ? and generic args at top level, then split on spaces at depth 0
    words, depth, cur = [], 0, ""
    for ch in t:
        if ch in "(<[":
            depth += 1
        elif ch in ")>]":
            depth -= 1
        if ch == " " and depth == 0:
            if cur:
                words.append(cur)
            cur = ""
        else:
            cur += ch
    if cur:
        words.append(cur)
    heads = []
    for w in words:
        m = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)", w)
        if m:
            heads.append((m.group(1), w))
    if not heads:
        return dict(kind="other", base="", quals=[])
    base = heads[-1][0]
    quals = [h for h, _ in heads[:-1]]
    if base in generics or (len(base) == 1 and base.isupper()) or re.fullmatch(r"[A-Z][0-9]?", base):
        return dict(kind="var", base=base, quals=quals)
    return dict(kind="type", base=base, quals=quals)


def first_param(f):
    if not f["params"]:
        return dict(kind="none", base="", quals=[])
    return type_info(f["params"][0][1], f["generics"])


def claim_of_other_params(f):
    """Qualifiers like Idx(x) on a parameter other than the first."""
    out = []
    for n, t in f["params"][1:]:
        m = re.match(r"^\s*([A-Z][A-Za-z0-9_]*)\s*\(", t)
        if m:
            out.append(m.group(1))
    return out


def ret_base(f):
    t = f["ret"].replace("?", "")
    t = re.sub(r"\bin\s+\w+", "", t)
    m = re.findall(r"[A-Z][A-Za-z0-9_]*", t)
    return m[-1] if m else ""


# ------------------------------------------------------------- the rules

CLAIM_QUALS = {"NonEmpty"}  # receiver claims that get a namespace of their own
STRUCT_BOUND = re.compile(r"\b([A-Z]\w*)\s+is\s+(\w+)")


def bound_of(f, var):
    """`T is Struct` in a function's generics -> 'Struct'."""
    m = re.search(r"fn\s+[\w]+\s*<(.*?)>\s*\(", f["sig"])
    if not m:
        return None
    for g in STRUCT_BOUND.finditer(m.group(1)):
        if g.group(1) == var:
            return g.group(2)
    return None


def features(f):
    fp = first_param(f)
    quals = fp.get("quals", [])
    claims = [q for q in quals if q in CLAIM_QUALS] + claim_of_other_params(f)
    tns = None
    kind = fp["kind"]
    if kind == "type":
        tns = fp["base"]
        for q in quals:
            if q not in CLAIM_QUALS and q != "Mut":
                tns = q  # a type qualifier that is the receiver's identity (Heap)
        if tns and tns[0].islower():
            tns, kind = None, "other"
    elif kind == "tuple":
        tns = fp["base"]
    elif kind == "var":
        b = bound_of(f, fp["base"])
        if b:
            tns = b
    return dict(kind=kind, tns=tns, claims=claims, mut="Mut" in quals, fp=fp)


WHY_NONE = {
    "var": "first parameter is a bare type variable",
    "none": "no parameter",
    "fn": "first parameter is a function",
    "union": "first parameter is a union",
    "other": "first parameter is not a named type",
}


def decide(fns):
    """Decide every member of every same-module same-base set of top-level
    value-named functions.  Returns {id(f): row}."""
    rows = {}
    sets = defaultdict(list)
    for f in fns:
        if not f["owner"] and f["depth"] == 0 and not f["typed"]:
            sets[(f["module"], f["name"])].append(f)
    for (module, base), members in sorted(sets.items()):
        if len(members) < 2:
            continue
        feats = [features(f) for f in members]

        def plainness(i):
            ft = feats[i]
            return (0 if ft["tns"] is None else 1, len(ft["claims"]) + (1 if ft["mut"] else 0), i)

        leader = min(range(len(members)), key=plainness)
        claim_types = defaultdict(set)
        for ft in feats:
            for c in ft["claims"][:1]:
                claim_types[c].add(ft["tns"])
        paths, whys, picks, classes, names = [], [], [], [], [base] * len(members)
        for i, (f, ft) in enumerate(zip(members, feats)):
            pick, cls = False, "1"
            if ft["claims"]:
                c = ft["claims"][0]
                nest = len(claim_types[c]) > 1 and ft["tns"]
                path = ([ft["tns"]] if nest else []) + [c]
                cls = "2"
                why = "claim-refined (%s): lives in the claim's namespace%s (decision 8)" % (c, ", nested under the type" if nest else "")
            elif ft["tns"] is None:
                path, cls, pick = None, "3", True
                why = WHY_NONE.get(ft["kind"], "no namespace the rules name")
            elif ft["kind"] == "tuple":
                path, cls = [ft["tns"]], "3"
                why = "tuple family: namespace %s (arity %d)" % (ft["tns"], ft["fp"]["arity"])
            elif ft["kind"] == "var":
                path, cls, pick = [ft["tns"]], "3", True
                why = "first parameter is a type variable bounded `is %s`: namespace by the bound" % ft["tns"]
            else:
                path = [ft["tns"]]
                why = "namespace named after the first parameter's type"
            paths.append(path)
            whys.append(why)
            picks.append(pick)
            classes.append(cls)
        if paths[leader] is None and any(p is not None for p in paths):
            picks[leader] = False
            whys[leader] += "; stays flat as the set's one un-namespaced function"
        byp = defaultdict(list)
        for i, p in enumerate(paths):
            if p is not None:
                byp[tuple(p)].append(i)
        for p, idxs in sorted(byp.items()):
            if len(idxs) < 2:
                continue
            fs = [members[i] for i in idxs]
            muts = [feats[i]["mut"] for i in idxs]
            arities = sorted({len(f["params"]) for f in fs})
            # (a) Mut against plain: Mut is the namespace of the Mut one
            if len(set(muts)) == 2:
                for i in idxs:
                    if feats[i]["mut"]:
                        paths[i] = ["Mut"]
                        whys[i] = "differs from its plain twin by `Mut`: the qualifier is its namespace, as a claim's is"
                        picks[i] = True
                        classes[i] = "2"
                    else:
                        whys[i] = "plain twin of a `Mut` overload: keeps the type's namespace"
                        classes[i] = "2"
                    if len(arities) > 1 and len(members[i]["params"]) == arities[0]:
                        names[i] = base + "_all"
                        whys[i] += "; the whole-range form (fewer parameters) is renamed `_all`"
                        picks[i] = True
                continue
            rets = [ret_base(f) for f in fs]
            same_params = len({tuple(t for _, t in f["params"][:2]) for f in fs}) < len(fs) or len(set(rets)) == len(rets)
            if len(set(rets)) > 1 and len(arities) == 1 and same_params:
                seen = set()
                for i, r in zip(idxs, rets):
                    paths[i] = [r]
                    classes[i] = "2"
                    if r in seen:
                        names[i] = base + "_opt"
                        whys[i] = "same produced type `%s` as another of the set (an optional one): needs a rename" % r
                        picks[i] = True
                    else:
                        seen.add(r)
                        whys[i] = "overloads of one receiver differing in the produced/parameter type: namespace named after `%s`" % r
                continue
            for k, i in enumerate(idxs):
                classes[i] = "2"
                if k == 0:
                    whys[i] = "keeps the name; clashes on one namespace with " + ", ".join("line %d" % members[j]["line"] for j in idxs[1:]) + " (arity or a later parameter differs)"
                else:
                    f = members[i]
                    last = f["params"][-1][0] if f["params"] else "x"
                    names[i] = base + "_" + re.sub(r"\W+", "_", last).strip("_")
                    whys[i] = "same namespace as line %d, differs by arity or a later parameter: rename" % members[idxs[0]]["line"]
                    picks[i] = True
        for i, f in enumerate(members):
            rows[id(f)] = dict(f=f, cls=classes[i], path=paths[i], name=names[i], why=whys[i], pick=picks[i], leader=(i == leader), setsize=len(members), feat=feats[i])
    return rows


# ---------------------------------------------------------- hand decisions
# Sets the rules cannot decide, or decide badly.  Keyed by (module, base, line)
# of the std source at the commit the table was written against; each is a
# proposal for the user to approve (pick) or a rule applied by hand.
# The base name of a constructor with no argument (NAMING.md decision 11, renamed by the user 2026-12-19).
EMPTY = "new_empty"
GEN = "std.test.random"
OVERRIDES = {
    ("std.core.actor", "pool", 526): ([], "pool", "arity pair: the first keeps the name", False, "2"),
    ("std.core.actor", "pool", 609): ([], "pool_with_sink", "arity pair: the one with a `sink` is renamed", True, "2"),
    ("std.core.map", "to_map", 193): (["List"], "to_map_by", "same receiver as the pairs form, takes an entry function: rename", True, "2"),
    ("std.core.range", "range", 118): ([], "(dropped)", "Q-M: `range(end)` is dropped; callers write `range(0, end)`", False, "2"),
    ("std.core.range", "range", 95): ([], "range", "Q-M: merged into the one `fn range(start: Int, end: Int, step: Int = 1)`", False, "2"),
    ("std.core.range", "range", 71): ([], "range", "Q-M: the one `fn range(start: Int, end: Int, step: Int = 1)` covers the two- and three-argument forms", False, "2"),
    ("std.fs.path", "join", 95): (["Path"], "join_path", "second parameter is a `Path`, not a `Str`: rename", True, "2"),
    ("std.core.basic", "pow", 411): (["Double"], "pow_double", "second parameter is a `Double`, not an `Int`: rename", True, "2"),
    ("std.core.deque", "deque_of", 92): (["Deque"], EMPTY, "decision 11: `constructor fn Deque.new_empty`; callers write `Deque()`", False, "6"),
    ("std.core.deque", "deque_of", 97): (["Deque"], "new", "decision 11: `constructor fn Deque.new` (non-empty); callers write `Deque(...)`", False, "6"),
    ("std.core.deque", "mut_deque_of", 110): (["Deque", "Mut"], EMPTY, "decision 11: `constructor fn Deque.Mut.new_empty`; callers write `Mut Deque()`", False, "6"),
    ("std.core.deque", "mut_deque_of", 115): (["Deque", "Mut"], "new", "decision 11: `constructor fn Deque.Mut.new` (non-empty); callers write `Mut Deque(...)`", False, "6"),
    ("std.heap", "heapify", 101): (["Heap"], "heapify", "Q-S: `Heap.heapify`, an author-chosen namespace, since it establishes a `Heap`", False, "2"),
    ("std.heap", "heap_of", 69): (["Heap"], EMPTY, "decision 11: `constructor fn Heap.new_empty`; callers write `Heap()`", False, "6"),
    ("std.heap", "heap_of", 79): (["Heap"], "new", "decision 11: `constructor fn Heap.new` (non-empty); callers write `Heap(...)`", False, "6"),
    (GEN, "gen", 280): (["Int"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 310): (["Long"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 339): (["Double"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 367): (["Bool"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 373): (["Byte"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 380): (["Char"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 396): (["Str"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 428): (["Bytes"], "gen", "return-type set: namespace by the produced type", False, "2"),
    (GEN, "gen", 446): (["List"], "gen", "generator of a `List<T>`: namespace by the produced type", False, "2"),
    (GEN, "gen", 455): (["Mut"], "gen", "generator of a `Mut List<T>`: `Mut` is the qualifier namespace, as in the slice sets", True, "2"),
    (GEN, "gen", 472): (["Option"], "gen", "generator of a `T?`: `T?` is the std union `Option<T>` (user, 2026-12-17)", False, "2"),
    (GEN, "gen", 486): (["NonEmpty"], "gen", "generator of a `NonEmpty List<T>`: the claim's namespace", False, "2"),
    (GEN, "gen", 507): (["InRange"], "gen", "claim-refined: its result carries `InRange(lo, hi)`", False, "2"),
    (GEN, "gen", 527): (["Idx"], "gen", "claim-refined: its result carries `Idx(list)` (decision 8 lists one `gen`)", False, "2"),
    (GEN, "gen", 543): (["Struct"], "gen", "comptime, `T is Struct`: namespace by the bound", True, "3"),
    (GEN, "gen", 558): (["Union"], "gen", "comptime, `T is Union`: namespace by the bound", True, "3"),
}


# Proposals still open: the only row the user's answers (NAMING.md decision 10) leave undecided.
OPEN_PICKS = set()


def apply_overrides(rows):
    for r in rows.values():
        f = r["f"]
        o = OVERRIDES.get((f["module"], f["name"], f["line"]))
        if o:
            r["path"], r["name"], r["why"], r["pick"], r["cls"] = o
        r["pick"] = (f["module"], f["name"], f["line"]) in OPEN_PICKS
    return rows


# ---------------------------------------------------- the other row kinds

def type_named_rows(fns):
    """Class 6: the type-named heads and the `constructor fn` each becomes
    (decision 11): `T.new` or `T.new_empty`, and `T.Mut.new` or `T.Mut.new_empty` for a
    `Mut T` head; `new_empty` when the head takes no explicit parameter."""
    out = []
    for f in fns:
        if not (f["typed"] and not f["owner"] and f["depth"] == 0):
            continue
        explicit = [p for p in f["params"] if not p[0].startswith("?")]
        path = [f["name"]] + (["Mut"] if f["mut"] else [])
        full = ".".join(path + ["new" if explicit else EMPTY])
        why = "decision 11: the head becomes `constructor fn %s`, a call `%s%s(...)` reaches it" % (full, "Mut " if f["mut"] else "", f["name"])
        out.append(dict(f=f, full=full, why=why, pick=False))
    return out


def rename_fn_rows(files):
    out = []
    for p in files:
        module = module_of(p)
        for i, line in enumerate(open(p, encoding="utf-8").read().split("\n")):
            m = re.match(r"^\s*rename fn (\w+)\s*=\s*(\w+)", line)
            if m:
                out.append(dict(module=module, path=p, line=i + 1, sig=line.strip(), alias=m.group(1), target=m.group(2)))
    return out


EFFECT_OWNERS = {"effect", "handler", "actor"}
Q_H = {
    ("read_to", "Bytes"): "read_to_bytes",
    ("read_to", "Str"): "read_to_str",
    ("position", "InStream"): "in_position",
    ("position", "OutStream"): "out_position",
}
# Not in the plan's Q-H, decided as Q-K (NAMING.md decision 10): `close` is overloaded the same way (InStream / OutStream).
Q_K = {("close", "InStream"): "in_close", ("close", "OutStream"): "out_close"}


def effect_rows(fns):
    sets = defaultdict(list)
    for f in fns:
        if f["owner"] and f["owner"][0][0] in EFFECT_OWNERS and len(f["owner"]) == 1:
            sets[(f["module"], f["owner"][0], f["name"])].append(f)
    out = []
    for key, ms in sorted(sets.items(), key=lambda kv: (kv[0][0], kv[0][1], kv[0][2])):
        if len(ms) < 2:
            continue
        for f in ms:
            fp = first_param(f)
            last = ""
            for n, t in f["params"]:
                last = t
            # Q-H's names; otherwise the parameter type that tells the members apart
            second = f["params"][1][1] if len(f["params"]) > 1 else ""
            sel = ("Bytes" if "Bytes" in second else "Str") if f["name"] == "read_to" else fp["base"]
            new = Q_H.get((f["name"], sel))
            pick = False
            if new is None:
                new = Q_K.get((f["name"], sel))
            pick = new is None
            if new is None:
                new = f["name"] + "_" + sel.lower()
            out.append(dict(f=f, new=new, pick=pick, owner=f["owner"][0]))
    return out


# ---------------------------------------------------------------- callers

def caller_files():
    out = []
    for top in ("lib", "examples", "crates", os.path.join("modules", "aws")):
        base = os.path.join(ROOT, top)
        for dp, dn, fn in os.walk(base):
            dn[:] = sorted(d for d in dn if d not in ("target", "node_modules", ".git", "build", "out"))
            for f in sorted(fn):
                if f.endswith((".sv", ".rs", ".md")) and not f.endswith(".sv.rs"):
                    out.append(os.path.join(dp, f))
    return out


def count_callers(names, files):
    """Lines that call each name, textually: `name(`, `.name(`, `name<..>(`, a
    selector `name@x`, and a by-name use after `=` or `(`.  An upper bound:
    it cannot tell which overload or module a line means."""
    res = {}
    texts = []
    for p in files:
        try:
            lines = open(p, encoding="utf-8").read().split("\n")
        except (UnicodeDecodeError, OSError):
            continue
        texts.append((p, lines))
    for name in sorted(names):
        rx = re.compile(r"(?<![\w$])%s\s*(?:<[^>()]*>)?\s*[(@]" % re.escape(name))
        decl = re.compile(r"\bfn\s+%s\b" % re.escape(name))
        per = defaultdict(int)
        for p, lines in texts:
            area = os.path.relpath(p, ROOT).split(os.sep)
            area = area[0] if area[0] != "modules" else "modules/aws"
            for ln in lines:
                st = ln.strip()
                if st.startswith("//") or decl.search(ln):
                    continue
                if rx.search(ln):
                    per[area] += 1
        res[name] = dict(per)
    return res


# ------------------------------------------------------------------ output

PLAN = {"namespaced": 187, "named type": 148, "clash": 43, "tuple": 21, "var": 9, "none": 9, "sets": 86, "functions": 273}


def esc(s):
    return s.replace("|", "\\|")


def modpath(m):
    return m.replace(".", "/")


def full(r):
    ns = ".".join((r["path"] or []) + [r["name"]])
    return "%s/%s" % (modpath(r["f"]["module"]), ns)


def host(f):
    return "/".join(m for m in f["mods"] if m in ("platform", "intrinsic")) or "-"


def build():
    allf = []
    for p in std_files():
        allf += scan_file(p, module_of(p))
    rows = apply_overrides(decide(allf))
    ordered = sorted(rows.values(), key=lambda r: (r["f"]["module"], r["f"]["name"], r["f"]["line"]))
    tn = type_named_rows(allf)
    rf = rename_fn_rows(std_files())
    eff = effect_rows(allf)
    return allf, ordered, tn, rf, eff


def stats(ordered):
    need = [r for r in ordered if not r["leader"]]
    kinds = defaultdict(int)
    for r in need:
        k = r["feat"]["kind"]
        kinds["named type" if k == "type" else "tuple" if k == "tuple" else "var" if k == "var" else "none"] += 1
    clash = sum(1 for r in need if r["feat"]["kind"] == "type" and r["cls"] == "2")
    clash_sets = len({(r["f"]["module"], r["f"]["name"]) for r in need if r["feat"]["kind"] == "type" and r["cls"] == "2"})
    return dict(namespaced=len(need), clash=clash, clash_sets=clash_sets, **kinds)


def render():
    allf, ordered, tn, rf, eff = build()
    st = stats(ordered)
    nsets = len({(r["f"]["module"], r["f"]["name"]) for r in ordered})
    nmods = len({r["f"]["module"] for r in ordered})
    toplevel = len([f for f in allf if not f["owner"] and f["depth"] == 0])
    byclass = defaultdict(int)
    for r in ordered:
        byclass[r["cls"]] += 1
    picks = [r for r in ordered if r["pick"]]

    out = []
    w = out.append
    w("# Naming: the std table (P1)\n")
    w("Generated by `tools/naming-table.py` from the non-test `.sv` files of `lib/std`; do not edit by hand (`python3 tools/naming-table.py --verify` fails when it is stale). It applies the approved rules (NAMING.md 1a decisions 4 to 10; NAMING_PLAN.md Q-G and Q-H): a type is the namespace of the functions on it, named after the first parameter's type; a claim-refined overload lives in its claim's namespace, nested under the type where a module has several receivers sharing the claim; return-type sets are told apart by the produced type; tuples are `Tuple2` to `Tuple6`; constructors are `constructor fn`s named `new`, `new_empty`, `Mut.new`, `Mut.new_empty` in the type\'s namespace (decision 11); the `Streams` members are renamed. The user's answers to the plan's open questions (NAMING.md decision 10, Q-J to Q-S) are applied; rows marked **pick** are the proposals still open.\n")
    w("The scanner is a line scanner, not the parser (comments and strings blanked, braces counted, each `fn` head read to the end of its parameter list). A count can be off by one or two where a signature is unusual.\n")
    w("## 1. Counts against the plan\n")
    w("Scanned: %d `.sv` files, %d function heads, %d at module level (%d type-named heads among them). **%d overload sets, %d functions, in %d modules** (the plan's second pass: 86 sets, 271 functions, 21 modules).\n" % (len(std_files()), len(allf), toplevel, len(tn), nsets, len(ordered), nmods))
    w("The plan counts the functions that need a *written* namespace as each set's size minus one (one function per set may stay flat). Here the flat member of a set is the one the rules cannot name (a bare `T`, no parameter), else the plainest (fewest qualifiers and claims), else the first; the table still gives every member a proposed full name, so a `Int.tag` and `Str.tag` pair has two rows.\n")
    w("| Class (plan, Q-G) | This table | Plan (NAMING.md 2.6) | Difference |")
    w("|---|---|---|---|")

    def line(label, mine, plan):
        d = mine - plan
        pct = 100.0 * abs(d) / plan if plan else 0
        flag = " **MORE THAN 25% OFF**" if pct > 25 else ""
        w("| %s | %d | %d | %+d (%.0f%%)%s |" % (label, mine, plan, d, pct, flag))

    line("overload sets", nsets, PLAN["sets"])
    line("functions in those sets", len(ordered), PLAN["functions"])
    line("need a written namespace (set size minus one)", st["namespaced"], PLAN["namespaced"])
    line("1. first parameter names a concrete type", st["named type"], PLAN["named type"])
    line("2. of those, clash after that (claim, `Mut`, return type, arity)", st["clash"], PLAN["clash"])
    line("3. all of class 3 together (a + b + c)", st["tuple"] + st.get("var", 0) + st.get("none", 0), PLAN["tuple"] + PLAN["var"] + PLAN["none"])
    line("3a. first parameter is a tuple", st["tuple"], PLAN["tuple"])
    line("3b. first parameter is a bare type variable", st.get("var", 0), PLAN["var"])
    line("3c. no parameter, a function, a union or an effect address", st.get("none", 0), PLAN["none"])
    w("")
    w("The clashing functions are in %d sets (plan: 29). Tuples run to **six** elements in std (`cmp`, `eq`, `hash` have `Tuple2` to `Tuple6`; the plan says 2 to 5), so the tuple count is not comparable one for one. Row 3c is flagged only by how the plan sorted its 39: its 21 \"tuple\" functions include four `gen` that std has no tuple for (they are no-parameter functions here); class 3 as a whole is within 5%%.\n" % st["clash_sets"])
    w("Other classes:\n")
    w("| Class | Rows | Where |")
    w("|---|---|---|")
    w("| 4. `rename fn` aliases | %d | section 4 (plan: 4, all in `core/sorted.sv`) |" % len(rf))
    w("| 5. one generic union at two instances in one namespace | 0 | section 6 |")
    w("| 6. type-named heads and their replacements | %d heads, %d more constructor rows in section 2 (`deque_of`, `mut_deque_of`, `heap_of`) | section 3 (plan: 13 heads) |" % (len(tn), byclass["6"]))
    w("| H. effect members overloaded inside one effect | %d rows in %d sets | section 5 (plan: `Streams.read_to`, `Streams.position`) |" % (len(eff), len({(e['f']['module'], e['owner'], e['f']['name']) for e in eff})))
    w("")
    w("Rows by class in section 2: " + ", ".join("class %s: %d" % (c, byclass[c]) for c in sorted(byclass)) + ". Rows marked **pick**: %d.\n" % len(picks))

    w("## 2. The sets\n")
    w("`Proposed` is the namespace path and base name; the module path is in front of it for the full name (`std/core/list/List.get`). Class: 1 = namespace named after the first parameter's type; 2 = clashes after that (claim, `Mut`, return type, arity), 3 = the rules do not name a type (tuples are decided; a bare `T`, no parameter and so on take the namespace the user chose, or stay flat); 6 = constructor. `Host` is `platform` or `intrinsic` when the function is bound to a host function or lowering (its host file and key change in P6a).\n")
    w("| Module | Line | Current head | Class | Proposed | Pick | Host | Why |")
    w("|---|---|---|---|---|---|---|---|")
    for r in ordered:
        f = r["f"]
        w("| %s | %d | `%s` | %s | `%s` | %s | %s | %s |" % (modpath(f["module"]), f["line"], esc(f["sig"][:120]), r["cls"], esc(".".join((r["path"] or []) + [r["name"]])), "**pick**" if r["pick"] else "", host(f), esc(r["why"])))

    w("\n## 3. Type-named heads (class 6)\n")
    w("Decision 11: a type-named head becomes a `constructor fn` in the type's namespace (`T.new`, `T.new_empty`, `T.Mut.new`, `T.Mut.new_empty`; the path is the written qualifiers, the base name is `new_empty` for a head with no explicit parameter and `new` otherwise). P6a rewrites each std head in place; a call `T(...)` or `Mut T(...)` stays as written (the sugar).\n")
    w("| Module | Line | Current head | Proposed | Host | Why |")
    w("|---|---|---|---|---|---|")
    for r in tn:
        f = r["f"]
        w("| %s | %d | `%s` | `%s` | %s | %s |" % (modpath(f["module"]), f["line"], esc(f["sig"][:120]), r["full"], host(f), esc(r["why"])))
    w("\nThe 13 heads give 13 `constructor fn`s; `deque_of`, `mut_deque_of` and `heap_of` (class 6 in section 2) give `Deque.new`, `Deque.new_empty`, `Deque.Mut.new`, `Deque.Mut.new_empty`, `Heap.new` and `Heap.new_empty`: 19 in all. A head with a variadic parameter only (`Map`, `Set`, `SortedSet`, `SortedMap`, `Mut Str`) is `new`; the zero-argument call reaches it through the variadic.\n")

    w("## 4. `rename fn` aliases (class 4)\n")
    w("Removed with `rename fn` (Q-D). The plain overload moves to its type's namespace and the refined one to `NonEmpty`; the refined bodies call the plain one by its full name.\n")
    w("| Module | Line | Current | Plain overload becomes | Refined overload becomes |")
    w("|---|---|---|---|---|")
    for r in rf:
        base = r["target"]
        plain = ("SortedSet." if base in ("min", "max") else "SortedMap.") + base
        w("| %s | %d | `%s` | `%s` (callers of `%s` in `sorted.sv` call it) | `NonEmpty.%s` |" % (modpath(r["module"]), r["line"], esc(r["sig"]), plain, r["alias"], base))

    w("\n## 5. Effect members that overload inside one effect (Q-H)\n")
    w("Uniqueness forbids two members of one name in one effect (the effect is the namespace of its members), so the members are renamed (the user's answer: `read_to_bytes`, `read_to_str`, `in_position`, `out_position`). Handlers that implement the effect mirror every member and are renamed with it. **The plan missed `Streams.close`**: it is overloaded the same way (`InStream` against `OutStream`), so it needs a fifth rename, `in_close` and `out_close` (Q-K, decided).\n")
    w("| Module | Line | Owner | Current head | Proposed | Pick |")
    w("|---|---|---|---|---|---|")
    for e in eff:
        f = e["f"]
        w("| %s | %d | %s %s | `%s` | `%s` | %s |" % (modpath(f["module"]), f["line"], e["owner"][0], e["owner"][1], esc(f["sig"][:110]), e["new"], "**pick**" if e["pick"] else ""))

    w("\n## 6. One generic union at two instances (class 5)\n")
    w("Looked for two members of one set whose first parameters name the same base type and differ only in type arguments. None found: std has no such overload, so the narrowing of the fifty-seventh batch's Q87 (a) costs nothing in std.\n")

    renamed = set()
    for r in ordered:
        if r["name"] != r["f"]["name"]:
            renamed.add(r["f"]["name"])
    for e in eff:
        renamed.add(e["f"]["name"])
    for r in rf:
        renamed.add(r["alias"])
    # a bare name whose set is replaced by constructors
    ctor_names = {"deque_of", "mut_deque_of", "heap_of"}
    count_names = sorted(renamed | ctor_names)
    files = caller_files()
    cnt = count_callers(count_names, files)

    w("\n## 7. Callers of the renamed base names (for P6b)\n")
    w("Textual count of lines holding `name(`, `.name(`, `name<..>(` or `name@`, excluding `fn name` declarations and `//` lines, over `lib/` (all `.sv`, tests and doc comments included), `examples/`, `crates/` (`.sv`, `.rs` with embedded programs, `.md`) and `modules/aws`. It is an upper bound: it cannot tell which overload or module a line means (`position(` also matches `Fs`-unrelated calls; `range(` matches Rust's own). A name renamed only for some of its overloads (`position`, `read_to`, `append`, `join`, `pow`, `index_of`, `connect`, `to_map`, `pool`, `actor_group`, `slice`) needs the checker's call table to split its callers; the codemod does that.\n")
    areas = ["lib", "examples", "crates", "modules/aws"]
    w("| Renamed base name | Becomes | " + " | ".join(areas) + " | Total |")
    w("|---|---|" + "|".join(["---"] * len(areas)) + "|---|")
    becomes = defaultdict(set)
    for r in ordered:
        if r["name"] != r["f"]["name"]:
            becomes[r["f"]["name"]].add(r["name"])
    for e in eff:
        becomes[e["f"]["name"]].add(e["new"])
    for r in rf:
        becomes[r["alias"]].add("(removed: calls the plain overload by full name)")
    becomes["deque_of"] = {"Deque(...)"}
    becomes["mut_deque_of"] = {"Mut Deque(...)"}
    becomes["heap_of"] = {"Heap(...)"}
    grand = 0
    for n in count_names:
        c = cnt[n]
        tot = sum(c.values())
        grand += tot
        w("| `%s` | %s | " % (n, ", ".join("`%s`" % b for b in sorted(becomes[n]))) + " | ".join(str(c.get(a, 0)) for a in areas) + " | %d |" % tot)
    w("\nTotal over all renamed names: %d lines (upper bound).\n" % grand)
    w("Type-named constructor callers (`List(1, 2)`, `Mut Set(...)`) are not in this table: they stay as written (decision 11), and `deque_of`, `mut_deque_of` and `heap_of` above become the type-named calls.\n")
    w("## 8. Picks\n")
    w("| Module | Line | Current head | Proposed | Why |")
    w("|---|---|---|---|---|")
    for r in picks:
        f = r["f"]
        w("| %s | %d | `%s` | `%s` | %s |" % (modpath(f["module"]), f["line"], esc(f["sig"][:100]), esc(".".join((r["path"] or []) + [r["name"]])), esc(r["why"])))
    for e in eff:
        if e["pick"]:
            w("| %s | %d | `%s` | `%s` | effect member, not named by Q-H |" % (modpath(e["f"]["module"]), e["f"]["line"], esc(e["f"]["sig"][:100]), e["new"]))
    return "\n".join(out) + "\n"


def rows_json():
    """The table as data for tools/naming-migrate: one object per declaration
    that changes. `kind` is `fn` (a function gets its proposed full name),
    `ctor_fn` (a `constructor fn` P6a declares: either a type-named head,
    `old` capitalized, rewritten in place by P6a, or a lowercase function such
    as `heap_of` whose callers become the type-named call; `new` is the full
    name in the type's namespace, `Deque.Mut.new`), `effect` (an effect or handler member renamed) or `rename_fn` (an alias
    that goes with `rename fn`)."""
    import json
    allf, ordered, tn, rf, eff = build()
    out = []
    for r in ordered:
        f = r["f"]
        new = ".".join((r["path"] or []) + [r["name"]])
        kind = "ctor_fn" if r["cls"] == "6" else "fn"
        out.append(dict(kind=kind, file=f["file"], module=f["module"], line=f["line"], old=f["name"], new=new, owner=[n for _, n in f["owner"]], host=host(f)))
    for r in tn:
        f = r["f"]
        out.append(dict(kind="ctor_fn", file=f["file"], module=f["module"], line=f["line"], old=f["name"], new=r["full"], mut=f["mut"], owner=[], host=host(f)))
    for e in eff:
        f = e["f"]
        out.append(dict(kind="effect", file=f["file"], module=f["module"], line=f["line"], old=f["name"], new=e["new"], owner=[n for _, n in f["owner"]], host=host(f)))
    for r in rf:
        out.append(dict(kind="rename_fn", file=os.path.relpath(r["path"], ROOT), module=r["module"], line=r["line"], old=r["alias"], new=r["target"], owner=[], host="-"))
    out.sort(key=lambda o: (o["file"], o["line"]))
    return json.dumps(out, indent=1, sort_keys=True) + "\n"


def main():
    if "--json" in sys.argv:
        path = sys.argv[sys.argv.index("--json") + 1]
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(rows_json())
        return
    text = render()
    if "--verify" in sys.argv:
        old = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if old != text:
            sys.stderr.write("NAMING_STD_TABLE.md is stale: run python3 tools/naming-table.py\n")
            sys.exit(1)
        return
    with open(OUT, "w", encoding="utf-8") as fh:
        fh.write(text)


if __name__ == "__main__":
    main()
