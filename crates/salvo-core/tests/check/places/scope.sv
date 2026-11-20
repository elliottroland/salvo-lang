// [expr-scope] `scope x { … }`: inside the body `.name` is `x.name`, written
// in before the checker, so a read, a write, a step and an `is` test of
// `.pos` are ones of `p.pos`, and `.f(a)` is `p.f(a)`. The innermost scope
// alone gives `.name` its meaning. Over a namespace, `.Thing` is the
// namespace's member first and the expected type's otherwise. `scope` is a
// keyword only where a statement starts with it and a subject follows.

struct Inner canbe Mut {
    n: Int
}

struct P canbe Mut {
    str: Str
    pos: Int
    maybe: Int?
    inner: Mut Inner
}

fn bump(i: Mut Inner) [] -> None => i: Mut {
    i.n = i.n + 1
}

fn shift(p: Mut P, by: Int) [] -> None => p: Mut {
    p.pos = p.pos + by
}

fn reads(p: P) [] -> Int {
    scope p {
        return .pos + .str.size()
    }
}

fn writes(p: Mut P) [] -> None => p: Mut {
    scope p {
        p.pos = 0
        ++.pos
        p.pos += 2
        p.shift(1)
        p.inner.n = 5
        bump(.inner)
        if .maybe is Int {
            //~ type[Int]
            type?(.maybe)
            //~ type[Int]
            type?(p.maybe)
        }
        // A line-leading `.` continues the line before it.
        let _size = .str
            .size()
        p.maybe = None
        //~ type[Int?]
        type?(p.maybe)
    }
}

fn walk(p: Mut P) [] -> None => p: Mut {
    scope p {
        while ++.pos is Idx(.str) {
            //~ type[Idx(p.str) Int]
            type?(.pos)
        }
    }
}

// The terminal form scopes the rest of the block; a `scope` over a member
// of the enclosing one names a place off its subject, and hides it.
fn nested(p: Mut P) [] -> Int => p: Mut {
    scope p ...
    p.pos = 1
    scope .inner {
        p.inner.n = .n + 2
        //~ error[struct-field-resolve:no-field]
        let _q = .pos
    }
    return .pos + .inner.n
}

namespace Shape {
    struct Circle {
        r: Int
    }
    struct Square {
        side: Int
    }
    fn unit() -> Shape.Circle {
        return Shape.Circle { r: 1 }
    }
}

type Shape = Shape.Circle | Shape.Square

namespace Other {
    struct Circle {
        d: Int
    }
    struct Triangle {
        n: Int
    }
}

type Other = Other.Circle | Other.Triangle

fn make(big: Bool) [] -> Shape {
    scope Shape {
        if big {
            return .Square { side: 10 }
        }
        return .unit()
    }
}

fn area(s: Shape) [] -> Int {
    scope Shape {
        when s {
            is .Circle {
                return s.r * s.r
            }
            is .Square {
                return s.side * s.side
            }
        }
    }
}

// The namespace first: `.Circle` is `Shape.Circle` even where the expected
// type has an `Other.Circle`; a name the namespace lacks falls back to the
// expected type's rule.
fn first(o: Other) [] -> Int {
    scope Shape {
        //~ error[is-union:no-arm-matches]
        if o is .Circle {
            return 1
        }
        if o is .Triangle {
            return o.n
        }
    }
    return 0
}

fn names() [] -> Int {
    let scope = 2
    return scope + 1
}

// [proj-handle] A writable-projection annotation over a value that has no
// place would bind a copy: refused. A read-only projection of a scalar is
// the number itself [copy-scalar-free], so that one binds a copy as written.
fn annotated(p: Mut P) [] -> None => p: Mut {
    //~ error[proj-handle:annotation-not-ref]
    let _q: proj(p) Mut Inner = Mut Inner { n: 0 }
    let _pos: proj(p) Int = p.pos
}

//--- not_a_place
struct P {
    pos: Int
}

fn make() [] -> P {
    return P { pos: 0 }
}

fn f() [] -> Int {
    //~ error[expr-scope:not-a-place]
    scope make() {
        return .pos
    }
}

//--- dot_outside
struct P {
    pos: Int
}

fn f(_p: P) [] -> Int {
    //~ error[expr-scope:dot-outside]
    return .pos
}

//--- subjects_resolve
struct P canbe Mut {
    pos: Int
    tag: Int
}

namespace Shape {
    struct Circle {
        r: Int
    }
}

type Shape = Shape.Circle

struct Scope {
    scope: Int
}

fn unused(p: P) [] -> Int {
    //~ warning[expr-scope:unused]
    scope p {
        return 1
    }
}

struct Holder {
    inner: P
}

// An unused inner scope over the outer's `.inner` is one warning: its
// subject is a use of the outer scope's.
fn nested_unused(h: Holder) [] -> Int {
    scope h {
        //~ warning[expr-scope:unused]
        scope .inner {
            return 1
        }
    }
}

fn misspelt() [] -> Int {
    scope nope {
        //~ error[name-ident-resolve:unknown]
        return .pos
    }
}

fn not_a_namespace() [] -> Shape {
    scope Shpae {
        //~ error[expr-scope:unknown-namespace]
        return .Circle { r: 1 }
    }
}

// A place scope hides an enclosing namespace scope: `.Circle` is the
// expected type's again.
fn hides(p: P) [] -> Shape {
    //~ warning[expr-scope:unused]
    scope Shape {
        scope p {
            let _t = .tag
            return .Circle { r: .pos }
        }
    }
}

// A line-leading `.` continues the line before it at any column, in a
// nested block and inside a lambda as anywhere.
fn columns(p: Mut P, xs: List<Int>) [] -> Int => p: Mut {
    scope p {
        if .pos > 0 {
            let n = xs
            .size()
            p.pos = n
        }
        p.tag = 2
        let total = xs.map((x: Int) -> Int {
            let y = x
                .copy()
            return y + .pos
        })
        return total.size()
    }
}

// `scope` begins a scope only with its subject on its line; otherwise it is
// a name like any other.
fn names(s: Scope) [] -> Int {
    let scope = 1
    scope = scope + s.scope
    let t = s
    scope = scope + t.scope
    return scope
}

fn conditions(s: Shape) [] -> Int {
    if s is .Circle {}
    return 0
}

//--- a_statement_cannot_begin_with_a_dot
// [expr-scope] [expr-wrap] A line-leading `.` continues the line before it,
// inside a scope as anywhere, so no statement begins with one: the block's
// first statement, the one place it could, is refused, naming the remedies
// (write the subject out, or `++.pos`).
struct P canbe Mut {
    pos: Int
}

fn f(p: Mut P) [] -> None => p: Mut {
    scope p {
        //~ error[expr-scope:leading-dot]
        .pos = 0
        ++.pos
    }
}
