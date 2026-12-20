// [union-arm-reading] [binder-projection] A name narrowed to one arm is that arm: it is written by
// assigning it, its payload through a binder (a `Mut` payload's fields land in the variable), and it
// is passed whole where its union is wanted.

//--- a_narrowed_name_is_written_by_assigning_it
type Count = One Int | Many Long

fn label(c: Count) [] -> Str => c {
    return when c {
        is One n { "one ${n}" }
        is Many n { "many ${n}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let o: Number = 3
    if o is Int n {
        o = n + 1
    }
    println("${o}")
    o = 5L
    println("${o}")
    let c: Count = One 3
    if c is One k {
        c = One(k + 10)
        println(label(c))
    }
    let r: Result<Int, Str> = Ok(4)
    if r is Ok v {
        r = Ok(v + 1)
    }
    println("${r}")
}
//= stdout
//= 4
//= 5
//= one 13
//= 5

//--- a_struct_payload_is_written_through_the_narrowed_name
struct P canbe Mut { x: Int }
type Slot = Held Mut P | Empty

fn bump(s: Slot) [] -> None => s {
    if s is Held p {
        p.x = p.x + 1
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

fn Str.f(s: Str) [] -> Str { return "str ${s}" }
fn Text.f(t: Text) [] -> Str {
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
        println(f(t))
        println(f(t :: Text))
    }
    println(f(t))
}
//= stdout
//= str a
//= text a
//= text a
//= text a

//--- a_recursive_arm_is_the_arm_or_its_child_as_written
// `Neg Expr` holds the union itself: `e` is the `Neg` value, and a binding names the child.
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
        return 7 + eval(e)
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
        println(label(w))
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

//--- a_decided_type_test_on_a_tagged_arm_binds_its_payload
// `w` narrowed to `Count` and tested `is Int` (a tag is transparent to a type test) binds its payload;
// on Kotlin the IR's whole `Int | Count Int` is the declaration's interface, not a positional union.
type U = Int | Count Int

fn main() [use] {
    use StdConsole()
    let u: U = Count 5
    let w: U = 0
    if u is Count {
        w = u
        if w is Int n { println("${n + 1}") }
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
