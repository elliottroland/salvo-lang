// [type-nullable] [kt-union-convert] [type-rewrap] A union narrowed to some
// arms and `None` passed where an optional of one arm is wanted reads that
// arm's payload and keeps `None`; a union passed where its own optional is
// wanted is the present value. On Kotlin the first was a cast of the wrapper
// (`ClassCastException: Union3$U3 cannot be cast to String`); on Rust the
// second passed a `Union3` where an `Option<Union3>` was wanted, which
// rustc refused.
//
// Compile-and-run data ([test-run-data]).

//--- the complement of a part into an optional parameter
struct Num { n: Int }
struct Txt { t: Str }
struct Nul { }
type Json = Num | Txt | Nul

fn f(s: Str?) -> Str {
    return s ?: "none"
}

fn parts(u: (Json | Str)?) -> Str {
    if u is Json {
        return "json"
    }
    return f(u)
}

fn main() [use] {
    use StdConsole()
    println(parts(Num { n: 1 }))
    println(parts("s"))
    println(parts(None))
}

type JsonOrStr = Json | Str
//= stdout
//= json
//= s
//= none

//--- a part into an optional parameter
struct Num { n: Int }
struct Txt { t: Str }
struct Nul { }
type Json = Num | Txt | Nul

fn f(s: Str?) -> Str {
    return s ?: "none"
}

fn g(j: Json?) -> Str {
    return when j {
        is Num { "num" }
        is Txt { "txt" }
        is Nul { "nul" }
        is None { "nj" }
    }
}

fn parts(u: (Json | Str)?) -> Str {
    if u is Json {
        return g(u ::)
    }
    return f(u)
}

fn listed(u: (Json | Str)?) -> Str {
    if u is Str | None {
        return f(u)
    }
    return "json"
}

fn whole(j: Json) -> Str {
    return g(j ::)
}

fn kept(j: Json) -> Str
=> !j {
    let o: Json? = j
    return g(o)
}

fn main() [use] {
    use StdConsole()
    println(parts(Txt { t: "t" }))
    println(parts("s"))
    println(parts(None))
    println(listed("l"))
    println(listed(None))
    println(listed(Nul { }))
    println(whole(Nul { }))
    println(kept(Num { n: 2 }))
}

type JsonOrStr = Json | Str
//= stdout
//= txt
//= s
//= none
//= l
//= none
//= json
//= nul
//= num

//--- the narrowed value used in a when arm
struct A { n: Int }

fn f(s: Str?) -> Str {
    return s ?: "none"
}

fn kind(x: Str | None | Int) -> Str {
    return when x {
        is Str | None { f(x) }
        is Int { "i" }
    }
}

fn three(x: A | Str | None | Int) -> Str {
    return when x {
        is A { "a" }
        is Int { "i" }
        is Str | None { f(x) }
    }
}

fn main() [use] {
    use StdConsole()
    println(kind("w"))
    println(kind(None))
    println(kind(1))
    println(three(A { n: 1 }))
    println(three(2))
    println(three("t"))
    println(three(None))
}

type AnyAStrInt = A | Str | Int
//= stdout
//= w
//= none
//= i
//= a
//= i
//= t
//= none

//--- a narrowed value as a local, a field and a result
fn f(s: Str?) -> Str {
    return s ?: "none"
}

struct Holder { v: Str | None | Int }

fn field(h: Holder) -> Str {
    if h.v is Str | None {
        return f(h.v)
    }
    return "int"
}

fn local(x: Str | None | Int) -> Str {
    if x is Int {
        return "int"
    }
    let y: Str? = x
    return f(y)
}

fn not_int(x: Str | None | Int) -> Str {
    if x !is Int {
        return f(x)
    }
    return "int"
}

fn result(x: Str | None | Int) -> Str?
=> !x {
    if x is Int {
        return "int"
    }
    return x
}

fn main() [use] {
    use StdConsole()
    println(field(Holder { v: "fv" }))
    println(field(Holder { v: None }))
    println(field(Holder { v: 3 }))
    println(local("l"))
    println(local(None))
    println(not_int("n"))
    println(not_int(None))
    println(not_int(4))
    println(f(result("r")))
    println(f(result(None)))
    println(f(result(5)))
}

type StrOrInt = Str | Int
//= stdout
//= fv
//= none
//= int
//= l
//= none
//= n
//= none
//= int
//= r
//= none
//= int

//--- a field through ?. on a narrowed wider union
// [op-safe-nav] The `?.` receiver is read as stored (`Box | Num | None`), so
// no native chain: both backends wrote one over the wrapper before.
struct Num { n: Int }
struct Box { s: Str? }

fn f(s: Str?) -> Str {
    return s ?: "none"
}

fn field(x: Box | Num | None) -> Str {
    if x is Box | None {
        return f(x?.s)
    }
    return "num"
}

fn main() [use] {
    use StdConsole()
    println(field(Box { s: "b" }))
    println(field(Box { s: None }))
    println(field(None))
    println(field(Num { n: 1 }))
}

type BoxOrNum = Box | Num
//= stdout
//= b
//= none
//= none
//= num

//--- a ?. link over several arms into an optional result
// [type-nullable] The link's `Int | Str` is the present value of the
// `Int | Str | None` result.
struct A { x: Int }
struct B { x: Str }

fn f(v: A | B) -> Int | Str {
    return when v {
        is A v_a { v_a.x }
        is B v_b { v_b.x.copy() }
    }
}

fn h(ab: A | B | None) -> Int | Str | None {
    return ab?.f()
}

fn name(r: Int | Str | None) -> Str {
    return when r {
        is Int { "i" }
        is Str { "s" }
        is None { "n" }
    }
}

fn main() [use] {
    use StdConsole()
    println(name(h(A { x: 1 })))
    println(name(h(B { x: "b" })))
    println(name(h(None)))
}

type AOrB = A | B
type IntOrStr = Int | Str
//= stdout
//= i
//= s
//= n
