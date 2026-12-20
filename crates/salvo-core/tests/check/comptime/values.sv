// ===== [comptime-value] a comptime `[when …]` or `[if …]` where a value goes
// is that value: stamping keeps one arm, and the expression is that arm's
// block [expr-block]. =====

//--- a_kept_arm_is_the_value
struct Inner { flag: Bool }
struct Point { x: Int, label: Str, inner: Inner }

fn Int.describe(n: Int) -> Str {
    return "int ${n}"
}

fn Str.describe(s: Str) -> Str {
    return "str ${s}"
}

fn Bool.describe(b: Bool) -> Str {
    return "bool ${b}"
}

// Per stamp, each copy's value is its one arm's, so `part` is a `Str` in
// every copy; a `refuse!` arm contributes nothing.
comptime fn describe<T is Struct>(v: T) -> Str => v {
    let out = Mut Str("${T.name}(")
    [for field in T.fields] {
        let part = [when field.type.kind] {
            is Struct { "<${describe@[site](v.[field])}>" }
            is Union { "union" }
            is Tuple { "tuple" }
            is FnType { refuse!("no fns") }
            is Opaque { describe@[site](v.[field]) }
        }
        let sep = [if field.last] { "" } else { ", " }
        out.(string/append)("${field.name}=${part}${sep}")
    }
    out.(string/append)(")")
    return out
}

fn Inner.describe(v: Inner) -> Str by describe
fn Point.describe(v: Point) -> Str by describe

// Expanded in place, with an arm of several statements, a dispatch over the
// names, nested values, and as a `return`'s value.
comptime fn width(p: Point) -> Int => p {
    let total = 0
    [for field in Point.fields] {
        let w = [when field.name] {
            is "x" {
                let base = p.x
                base * 2
            }
            is "label" { p.label.size() }
            is "inner" {
                [if field.last] {
                    let one = 1
                    one
                } else { 0 }
            }
        }
        total = total + w
    }
    return [if Point.mutable] { 0 } else { total }
}

//--- a_head_that_keeps_nothing_is_no_value
struct Inner { flag: Bool }
struct F { f: () -> Int }

// An `[if]` without an `else` whose condition does not hold keeps nothing,
// so the expression has no value: an error at the stamp.
comptime fn first<T is Struct>(v: T) -> Str => v {
    [for field in T.fields] {
        let t = [if field.type is Int] { "an int" }
        return t
    }
    return "none"
}

// A head that is the last line of a value head's kept body is the value too:
// the nested `[if]` keeps nothing for a field that is neither.
comptime fn second<T is Struct>(v: T) -> Str => v {
    [for field in T.fields] {
        let t = [if field.type is Int] { "an int" } else {
            [if field.type is Str] { "a str" }
        }
        return t
    }
    return "none"
}

// A refused arm is the refusal, and nothing more.
comptime fn kinds<T is Struct>(v: T) -> Str => v {
    [for field in T.fields] {
        let t = [when field.type.kind] {
            is Struct { "s" }
            is Union { "u" }
            is Tuple { "t" }
            is FnType { refuse!("no fns") }
            is Opaque { "o" }
        }
        return t
    }
    return "none"
}

//~ error[comptime-value:no-branch]
fn first(v: Inner) -> Str by first
//~ error[comptime-value:no-branch]
fn second(v: Inner) -> Str by second
//~ error[comptime-refuse:refused]
fn kinds(v: F) -> Str by kinds

//--- a_value_head_is_held_to_the_template_rules
struct Point { x: Int }

// Where it is declared, a `[when]` value's arms must cover every kind, as a
// statement's do.
comptime fn partial<T is Struct>(v: T) -> Int => v {
    [for field in T.fields] {
        //~ error[when-exhaustive:kind-arms-missing]
        let n = [when field.type.kind] {
            is Struct { 1 }
            is Opaque { 2 }
        }
        return n
    }
    return 0
}

//--- outside_a_comptime_fn_is_refused
fn plain() -> Int {
    //~ error[comptime-inline:outside-compfn]
    let x = [if true] { 1 }
    return x
}
