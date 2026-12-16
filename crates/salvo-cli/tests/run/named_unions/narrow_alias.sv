// [union-narrow-view] A name narrowed to one arm is a view of the arm's payload in the variable.
// A step or an assignment of the payload's type writes the payload of the arm in place; one of
// another arm's type writes the variable whole and ends the narrowing. [union-narrow-reading] A
// written type says otherwise: `x :: -Tag` for the payload, `x :: U.*` for the union, or a binding.

//--- a_write_through_a_narrowed_name
type Count = One Int | Many Long

fn label(c: Count) [] -> Str => c {
    return when c {
        is One { "one ${c :: -One}" }
        is Many { "many ${c :: -Many}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let o: Number = 3
    if o is Int {
        o++
        println("${o :: -Int}")
        o = 5
        println("${o + 1}")
        o = 5L
        println("${o}")
    }
    println("${o}")
    // A value of the payload's type assigned to the name is the variable's value again.
    let c: Count = One 3
    if c is One {
        c += 10
        println(label(c))
    }
    let r: Result<Int, Str> = Ok(4)
    if r is Ok {
        r++
    }
    println("${r}")
}
//= stdout
//= 4
//= 6
//= 5
//= 5
//= one 13
//= 5

//--- a_struct_payload_is_written_through_the_narrowed_name
struct P canbe Mut { x: Int }
type Slot = Held Mut P | Empty

fn bump(s: Slot) [] -> None => s {
    if s is Held {
        s.x = s.x + 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    let s: Slot = Held(Mut P { x: 1 })
    bump(s)
    bump(s)
    if s is Held s_held {
        println("${s_held.x}")
    }
}
//= stdout
//= 3

//--- the_program_says_which_reading_a_call_takes
type Text = Plain Str | Rich List<Str>

fn f(s: Str) [] -> Str { return "str ${s}" }
fn f(t: Text) [] -> Str {
    return when t {
        is Plain p { "text ${p}" }
        is Rich { "rich" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let t: Text = Plain "a"
    if t is Plain t_plain {
        println(f(t_plain))
        println(f(t :: Text.*))
        println(f(t :: Str))
        println(f(t :: Text))
    }
    println(f(t))
}
//= stdout
//= str a
//= text a
//= str a
//= text a
//= text a

//--- a_recursive_arm_is_the_arm_or_its_child_as_written
// `Neg Expr` holds the union itself: `e :: -Neg` is the child, `e :: Expr.*` the `Neg` value,
// and a binding names the child.
type Expr = Num Int | Neg Expr | Pos Expr

fn eval(e: Expr) -> Int => e {
    if e is Neg e_neg {
        return 0 - eval(e_neg)
    }
    return when e {
        is Num child { child }
        is Pos child { 1000 + eval(child) }
    }
}

fn wrapped(e: Expr) -> Int => e {
    if e is Neg {
        return 7 + eval(e :: Expr.*)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println("${eval(Neg(Pos(Num 3)))}")
    println("${wrapped(Neg(Num 3))}")
}
//= stdout
//= -1003
//= 4

//--- a_narrowed_value_entering_its_union_keeps_its_arm
// A narrowed `Count` assigned to or bound as a `U` is that `Count` value, never the `Int` arm
// its payload's type also names.
type U = Int | Count Int

fn label(u: U) [] -> Str => u {
    return when u {
        is Count n { "count ${n}" }
        is Int { "int" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let u: U = Count 5
    let w: U = 0
    if u is Count {
        w = u
        println(label(w :: U.*))
    }
    println(label(w))
    let z: U = Count 7
    if z is Count {
        let y: U = z
        println(label(y))
    }
}
//= stdout
//= count 5
//= count 5
//= count 7

//--- a_decided_type_test_on_a_tagged_arm_reads_its_payload
// [kt-union-set] `w` narrowed to `Count` and tested `is Int` (a tag is transparent to a type test) reads its
// payload; on Kotlin the IR's whole `Int | Count Int` is the declaration's interface, not a positional union.
type U = Int | Count Int

fn main() [use] {
    use StdConsole()
    let u: U = Count 5
    let w: U = 0
    if u is Count {
        w = u
        if w is Int { println("${w + 1}") }
    }
}
//= stdout
//= 6

//--- a_recursive_arm_of_a_field_is_bound_by_name
// A field narrowed to a recursive arm is read through an `is` binding, which says the arm.
type Expr = Num Int | Neg Expr | Pos Expr

fn eval(e: Expr) -> Int => e {
    return when e {
        is Num n { n }
        is Neg n { 0 - eval(n) }
        is Pos n { 1000 + eval(n) }
    }
}

struct Box1 { e: Expr }

fn field(b: Box1) -> Int => b {
    if b.e is Neg n {
        return 1 + eval(n)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println("${field(Box1 { e: Neg(Pos(Num 3)) })}")
}
//= stdout
//= 1004
