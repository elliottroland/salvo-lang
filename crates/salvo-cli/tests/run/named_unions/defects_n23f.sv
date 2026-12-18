// Defects found while building the named unions, each a program the checker accepted and a
// backend then failed on or computed wrongly (ROADMAP's former 0ej, 0ee, 0cy items).

//--- a_conditional_of_two_optionals_enters_the_optional_union_at_each_arm
// [option-arms] The join of `Double?` and `Int?` is an optional of a subset; its arms enter
// `Number?` at their ceiling positions.
type Number = Int | Long | Double
fn read_double(s: Str) -> Double? { return 2.5 }
fn read_int(s: Str) -> Int? { return 5 }
fn pick(c: Bool, s: Str) -> Number? {
    let v: Number? = if c { read_double(s) } else { read_int(s) }
    return v
}

fn main() [use] -> None {
    use StdConsole()
    let a = pick(true, "x")
    let b = pick(false, "x")
    if a is Double d { println("a double ${d}") } else { println("a other") }
    if b is Int i { println("b int ${i}") } else { println("b other") }
}
//= stdout
//= a double 2.5
//= b int 5

//--- a_value_lifted_into_a_nested_optional_of_a_union_enters_the_union
// [option] The value is an arm of the union, then present at each level.
type IntOrStr = Int | Str

fn describe(b: IntOrStr??) -> Str {
    if b is None { return "outer none" }
    if b is Int i { return "int ${i}" }
    if b is Str s { return "str ${s}" }
    return "inner none"
}

fn main() [use] -> None {
    use StdConsole()
    let a: IntOrStr?? = 3
    let b: IntOrStr?? = "x"
    let c: IntOrStr?? = None
    println(describe(a))
    println(describe(b))
    println(describe(c))
}
//= stdout
//= int 3
//= str x
//= outer none

//--- a_tag_over_an_optional_of_a_union_takes_a_plain_arm_value
// [tag-optional-payload] `G 3` for `G (IntOrStr?)` builds the union before the optional.
type IntOrStr = Int | Str
type W2 = G (IntOrStr?) | Other Int

fn show(w: W2) -> Str {
    return when w {
        is G g { if g is Int i { "int ${i}" } else { "other g" } }
        is Other o { "other ${o}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(G 3))
    println(show(Other 4))
}
//= stdout
//= int 3
//= other 4

//--- a_recursive_union_read_through_a_list_get_compiles
// A recursive union narrowed by `get` over a list and passed on.
type Expr = Lit Int | Neg Expr

fn depth(e: Expr) -> Int => e {
    return 0
}

fn f(xs: List<Expr>) -> Int => xs {
    let first = get(xs, 0) ?: return 0
    return depth(first)
}

fn main() [use] -> None {
    use StdConsole()
    println("${f(List<Expr>())}")
}
//= stdout
//= 0

//--- a_fn_value_held_in_a_declared_arm_is_built_and_called
// [rs-fn-arm] The arm holds the fn value; Rust stores it as an `Arc<dyn Fn>`.
type Verdict<T> = Good T | Bad T

fn run(f: Verdict<() -> Int>) -> Int {
    return when f {
        is Good g { g() }
        is Bad b { b() + 1 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let g: Verdict<() -> Int> = Good(() -> 41)
    let b: Verdict<() -> Int> = Bad(() -> 41)
    println(run(g))
    println(run(b))
}
//= stdout
//= 41
//= 42

//--- a_mut_armed_union_with_a_fn_arm_is_built_from_a_lambda
type Af = Mut A | F ((n: Int) -> Int)
struct A canbe Mut { n: Int }

fn poke(x: Af) -> Int {
    return when x {
        is A { 0 }
        is F f { f(1) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(poke(F((n: Int) -> n + 1)))
}
//= stdout
//= 2

//--- a_fn_value_read_from_a_place_or_named_enters_an_arm
type Verdict<T> = Good T | Bad T

fn forty_one() -> Int { return 41 }

fn call(v: Verdict<() -> Int>) -> Int {
    return when v {
        is Good g { g() }
        is Bad b { b() }
    }
}

fn wrap<T>(f: T) -> Verdict<T> => !f {
    return Good(f)
}

fn main() [use] -> None {
    use StdConsole()
    let f = () -> 11
    let a: Verdict<() -> Int> = Good(f)
    let b: Verdict<() -> Int> = Bad(f)
    let c: Verdict<() -> Int> = Good(forty_one)
    let d = wrap<() -> Int>(() -> 12)
    println(call(a) + call(b))
    println(call(c))
    println(call(d))
    println(f())
}
//= stdout
//= 22
//= 41
//= 12
//= 11

//--- a_list_of_a_union_with_literal_arms_keeps_the_union
// [type-literal] A variable bound to a declared union with literal arms is that union, not the
// base its literals widen to.
type Cmd = "go" | "stop" | Move Int

fn pick(x: Cmd) -> List<Cmd> => !x {
    let xs: List<Cmd> = List(x)
    return xs
}

fn how_many(xs: List<Cmd>) -> Int => xs {
    return 1
}

fn main() [use] -> None {
    use StdConsole()
    println(how_many(pick("go")))
    println(how_many(pick(Move 3)))
}
//= stdout
//= 1
//= 1

//--- a_list_of_a_union_with_literal_arms_is_an_ordinary_list
// [type-literal] A `List<Cmd>` of a union with literal arms is walked, built from literals and tags,
// sized, read, mapped and tested element by element like any list.
type Cmd = "go" | "stop" | Move Int

fn describe(c: Cmd) [] -> Str {
    return when c {
        is "go" { "going" }
        is "stop" { "stopping" }
        is Move n { "move ${n}" }
    }
}

fn count_moves(xs: List<Cmd>) [] -> Int {
    let n = 0
    for c in xs {
        if c is Move {
            n = n + 1
        }
    }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let xs: List<Cmd> = List<Cmd>("go", Move 3, "stop", Move 4)
    for c in xs {
        println(describe(c))
    }
    println("${size(xs)}")
    println("${get(xs, 1) is Move}")
    println("${get(xs, 0) is Move}")
    let ds = map(xs, describe)
    println(join(ds, ","))
    println("${count_moves(xs)}")
    let ys: Mut List<Cmd> = Mut List()
    add(ys, "stop")
    add(ys, Move 9)
    println("${size(ys)} ${count_moves(ys)}")
    let e = first(xs)
    println("${e is "go"}")
    println("${get(xs, 0) is "go"} ${get(xs, 1) is "stop"}")
    let m: Cmd = Move 5
    if m is Move {
        println("${size(List<Cmd>(m))}")
    }
}
//= stdout
//= going
//= move 3
//= stopping
//= move 4
//= 4
//= true
//= false
//= going,move 3,stopping,move 4
//= 2
//= 2 1
//= true
//= true false
//= 1
