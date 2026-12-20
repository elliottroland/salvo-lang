// [path-slash] A leading `/` names this module's own top level: `/cmp` is the
// top-level `cmp` of the file's module, `/Person.cmp` its `Person.cmp`, as a
// callee, a value and an implicit override. It names the one declaration of
// that full name, never a namespaced function it is the tail of.

//--- a callee, a value and an override
fn by_len(a: Str, b: Str) [] -> Int => a, b {
    return size(b) - size(a)
}

namespace Person {
    fn by_len(a: Str, b: Str) [] -> Int => a, b {
        return size(a) - size(b)
    }
}

fn apply(f: (Str, Str) -> Int) [] -> Int {
    return f("x", "yy")
}

fn callee() [] -> Int {
    return /by_len("a", "b") + /Person.by_len("a", "b")
}

fn value() [] -> Int {
    let f = /by_len
    let g = /Person.by_len
    return apply(f) + apply(g) + apply(/by_len) + apply(/Person.by_len)
}

fn override() [] -> Int {
    let ordered = sort(List("pear", "fig"), cmp = /by_len)
    let reversed = sort(List("pear", "fig"), cmp = /Person.by_len)
    return size(ordered) + size(reversed)
}

// The bare name reaches both, and is the ambiguity [fn-reach]; `/by_len` is not.
fn bare_is_ambiguous() [] -> Int {
    //~ error[fn-value-select:ambiguous]
    return apply(by_len)
}

//--- a slot identity written with a leading slash and a full name
fn by_len(a: Str, b: Str) [] -> Int => a, b {
    return size(b) - size(a)
}

namespace Person {
    fn by_len(a: Str, b: Str) [] -> Int => a, b {
        return size(a) - size(b)
    }
}

fn own_slot() [] -> Int {
    let m: Mut SortedSet<Str>(/by_len) = Mut SortedSet("a", cmp = /by_len)
    return size(m)
}

fn namespaced_slot() [] -> Int {
    let m: Mut SortedSet<Str>(Person.by_len) = Mut SortedSet("a", cmp = /Person.by_len)
    return size(m)
}

fn bare_slot_is_ambiguous() [] -> Int {
    //~ error[cmp-carry:ambiguous]
    let m: Mut SortedSet<Str>(by_len) = Mut SortedSet("a", cmp = /by_len)
    return size(m)
}

//--- a name the module does not declare at its top level
namespace Person {
    fn rank(a: Int) -> Int {
        return a
    }
}

fn missing() [] -> Int {
    //~ error[path-slash:own-no-fn]
    return /nothing(1)
}

fn tail_only() [] -> Int {
    //~ error[path-slash:own-no-fn]
    return /rank(1)
}

fn missing_value() [] -> Int {
    //~ error[path-slash:own-no-fn]
    let _f = /nothing
    return 0
}

fn full_name_is_there() [] -> Int {
    return /Person.rank(1)
}

//--- another module's top level is not this one's
// FILE: other.sv
export fn pick(n: Int) -> Int {
    return n
}
// FILE: main.sv
import other/

fn pick(n: Int) -> Int {
    return n + 1
}

fn mine() -> Int {
    return /pick(1)
}

fn theirs() -> Int {
    return other/pick(1)
}

//--- a slash with no name, and a path after it
fn alone() -> Int {
    //~ error[path-slash:own-no-name]
    return /
}

fn path_after(xs: List<Int>) -> Int {
    //~ error[path-slash:own-is-one-name]
    return /core/list/size(xs)
}
