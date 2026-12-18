// [free-widen] A union instance whose row of free-union members is a subset of another's is
// rebuilt as the other: the arm, then the payload (`Done`/`Fail` are the tags until std's
// `Result` lands). A member that sorts first moves every other member's position; a member that is
// a named union stays one member; `::` writes the rebuild at a call argument.

//--- a_member_that_sorts_first_moves_the_others
struct Beta { b: Int }
struct Gamma { g: Int }
struct Alpha { a: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn narrow(n: Int) -> Outcome<Int, Beta | Gamma> {
    if n == 1 { return Fail(Beta { b: 1 }) }
    if n == 2 { return Fail(Gamma { g: 2 }) }
    return Done n
}

fn wide(n: Int) -> Outcome<Int, Alpha | Beta | Gamma> {
    return narrow(n)
}

fn pass(r: Outcome<Int, Alpha | Beta | Gamma>) -> Outcome<Int, Alpha | Beta | Gamma> => !r {
    return r
}

fn wide_call(n: Int) -> Outcome<Int, Alpha | Beta | Gamma> {
    let r = narrow(n)
    return pass(r)
}

fn show(r: Outcome<Int, Alpha | Beta | Gamma>) -> Str => r {
    if r is Alpha { return "alpha ${r.a}" }
    if r is Beta { return "beta ${r.b}" }
    if r is Gamma { return "gamma ${r.g}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(show(wide(0)))
    println(show(wide(1)))
    println(show(wide(2)))
    println(show(wide_call(0)))
    println(show(wide_call(1)))
    println(show(wide_call(2)))
}
//= stdout
//= done
//= beta 1
//= gamma 2
//= done
//= beta 1
//= gamma 2

//--- a_member_union_and_a_struct_move_between_instances
struct Gamma { g: Int }
struct Alpha { a: Int }
type Mid = Mx Int | My Str
type Outcome<T, ...E> = Done T ?| Fail ...E

fn mids(n: Int) -> Outcome<Int, Mid | Gamma> {
    if n == 1 { return Fail(Mx 1) }
    if n == 2 { return Fail(My "s") }
    if n == 3 { return Fail(Gamma { g: 3 }) }
    return Done n
}

fn mids_wide(n: Int) -> Outcome<Int, Alpha | Gamma | Mid> {
    return mids(n)
}

fn show(r: Outcome<Int, Alpha | Gamma | Mid>) -> Str => r {
    if r is Alpha { return "alpha ${r.a}" }
    if r is Mid { return "mid" }
    if r is Gamma { return "gamma ${r.g}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(show(mids_wide(0)))
    println(show(mids_wide(1)))
    println(show(mids_wide(2)))
    println(show(mids_wide(3)))
}
//= stdout
//= done
//= mid
//= mid
//= gamma 3

//--- a_one_arm_union_named_by_its_own_tag_is_a_member
struct Tm { ms: Int }
type Code = Code Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn make(n: Int) -> Code {
    return Code n
}

fn show(c: Code) -> Str => c {
    return "${c}"
}

fn tell(r: Outcome<Int, Code | Tm>) -> Str => r {
    if r is Code r_code { return "code ${r_code}" }
    if r is Tm { return "tm ${r.ms}" }
    return "done"
}

fn widen(r: Outcome<Int, Code>) -> Outcome<Int, Code | Tm> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let c = make(3)
    println(show(c))
    let a: Outcome<Int, Code | Tm> = Fail(c)
    println(tell(a))
    let b: Outcome<Int, Code | Tm> = Fail(Tm { ms: 4 })
    println(tell(b))
    let d: Outcome<Int, Code | Tm> = Done 1
    println(tell(d))
    let e: Outcome<Int, Code> = Fail(Code 5)
    println(tell(widen(e)))
}
//= stdout
//= 3
//= code 3
//= tm 4
//= done
//= code 5

//--- a_tagged_arm_named_through_its_union_in_a_written_set
struct Circle { r: Int }
type Shape = Circle | Square Int | Dot

fn area(s: Shape.Circle | Shape.Square) -> Int => s {
    return when s {
        is Circle s_circle { s_circle.r * 3 }
        is Square s_square { s_square * s_square }
    }
}

fn whole(s: Shape.Circle | Shape.Square) -> Shape => !s {
    return s
}

fn name(s: Shape) -> Str => s {
    return when s {
        is Circle s_circle2 { "circle ${s_circle2.r}" }
        is Square s_square2 { "square ${s_square2}" }
        is Dot { "dot" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shape.Circle | Shape.Square = Circle { r: 2 }
    let b: Shape.Circle | Shape.Square = Square 4
    println(area(a))
    println(area(b))
    let c: Shape.Circle | Shape.Square = Circle { r: 5 }
    let d: Shape.Circle | Shape.Square = Square 7
    println(name(whole(c)))
    println(name(whole(d)))
}
//= stdout
//= 6
//= 16
//= circle 5
//= square 7

//--- a_let_and_a_field_take_a_widened_value
struct Beta { b: Int }
struct Gamma { g: Int }
struct Alpha { a: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Holder canbe Mut { r: Outcome<Int, Alpha | Beta | Gamma> }

fn narrow(n: Int) -> Outcome<Int, Beta | Gamma> {
    if n == 1 { return Fail(Beta { b: 1 }) }
    if n == 2 { return Fail(Gamma { g: 2 }) }
    return Done n
}

fn show(r: Outcome<Int, Alpha | Beta | Gamma>) -> Str => r {
    if r is Alpha { return "alpha ${r.a}" }
    if r is Beta { return "beta ${r.b}" }
    if r is Gamma { return "gamma ${r.g}" }
    return "done"
}

fn fill(h: Mut Holder, n: Int) -> None {
    h.r = narrow(n)
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, Alpha | Beta | Gamma> = narrow(1)
    println(show(a))
    let h = Mut Holder { r: Fail(Alpha { a: 9 }) }
    println(show(copy(h.r)))
    fill(h, 2)
    println(show(copy(h.r)))
    fill(h, 0)
    println(show(copy(h.r)))
}
//= stdout
//= beta 1
//= alpha 9
//= gamma 2
//= done
