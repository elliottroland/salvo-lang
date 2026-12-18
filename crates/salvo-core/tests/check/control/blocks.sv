// [expr-block] A `{ … }` where an expression or a statement starts is a
// block: its statements run in order in a scope of their own, and its value
// is its last line's, as an `if` arm's is.

//--- a_block_is_a_value_in_every_position
fn add(x: Int) -> Int {
    return x + 1
}

// As a `let`'s value, through several statements: the locals end with it.
fn through(n: Int) -> Int {
    let doubled = {
        let a = n * 2
        a + 1
    }
    type!(doubled: Int)
    return doubled
}

// As a call's argument, a `return`'s value, nested, and inside an
// interpolation.
fn positions(n: Int) -> Str {
    let a = add({
        let q = n * 3
        q
    })
    let b = {
        let inner = {
            let c = a + 1
            c * 2
        }
        inner + 1
    }
    let s = "${ { b } }"
    return {
        let t = "${a} ${s}"
        t
    }
}

// A last line that is a statement gives `None`, and so does an empty block;
// a last line that escapes gives `Never`, which contributes nothing to a
// join.
fn values(x: Int?) -> Int {
    let _none = {
        let _unused = 1
    }
    type!(_none: None)
    let _empty = {}
    type!(_empty: None)
    let v = if x is Int x_int { x_int } else { { return 0 } }
    type!(v: Int)
    return v
}

// As a statement, a scope: two blocks may each declare `t`.
fn scoped() [use] {
    use StdConsole()
    {
        let t = 1
        println("${t}")
    }
    {
        let t = "two"
        println(t)
    }
}

// The block always runs, so what it leaves of a name declared outside it
// stands after it: a guard inside narrows the code that follows. A narrowing
// an `if` inside it makes ends with that `if`.
fn guards(x: Int?) -> Int {
    {
        if x is None {
            return 0
        }
    }
    type!(x: Option.Some Int)
    let Some x_some = x
    return x_some
}

fn inner_if(x: Int?) -> Int {
    let y = {
        if x is Int {
            type!(x: Option.Some Int)
        }
        //~ type[Int?]
        type?(x)
        x ?: 0
    }
    return y
}

// A `,` inside type arguments on a block's first line is its statement's.
fn typed() -> Int {
    let n = {
        let m: Map<Str, Int> = Map("a": 1)
        m.size()
    }
    let k = {
        first<Int, Str>(n, "x")
    }
    return k
}

fn first<A, B>(a: A, _b: B) -> A => !a {
    return a
}

// A struct literal still opens with its `name:`.
struct P {
    a: Int,
    b: Int
}

fn lit() -> P {
    return { a: 1, b: 2 }
}

//--- what_a_block_declares_ends_with_it
fn leaks() -> Int {
    {
        let k = 1
        let _j = k
    }
    //~ error[name-ident-resolve:unknown]
    return k
}

fn hides(n: Int) -> Int {
    let a = n
    return a + {
        //~ error[var-no-shadow:already-declared]
        let a = 2
        a
    }
}

fn unread() -> Int {
    return {
        //~ warning[var-unused:never-used]
        let x = 1
        2
    }
}

fn mismatched() -> Int {
    //~ error[var-let-infer:annotation-mismatch]
    let v: Int = {
        "text"
    }
    return v
}

//--- a_move_inside_a_block_is_a_move
// The block is straight-line code: a value moved inside it is moved after it.
fn take(s: Str) -> Str => !s {
    return s
}

fn main() [use] {
    use StdConsole()
    let s = "a"
    {
        let _t = take(s)
    }
    //~ error[flow-use-after-move:consumed]
    println(s)
}

//--- a_brace_of_entries_is_a_block_that_does_not_parse
// [expr-block] [col-no-literal] There are no collection literals, so a bare
// brace holding entries is a block, and its line fails as a statement would:
// one error for the slip, and the parser recovers to parse what follows. A
// bracket is no list either: no expression starts with `[`.
fn set() -> Int {
    //~ error[syntax-expected:expression]
    let _s = { 1, 2, 3 }
    return 1
}

fn f(n: Int) -> Int {
    return n
}

fn pairs(a: Int, b: Int) -> Int {
    //~ error[syntax-expected:expression]
    let _t = { f(a), b }
    return 2
}

fn map() -> Int {
    //~ error[syntax-expected:expression]
    let _m = { "a": 1 }
    return 3
}

fn statement() -> Int {
    //~ error[syntax-expected:expression]
    { 1, 2 }
    return 4
}

fn bracket() -> Int {
    //~ error[syntax-expected:expression]
    let _l = [1, 2]
    return 5
}
