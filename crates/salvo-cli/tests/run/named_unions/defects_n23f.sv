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
