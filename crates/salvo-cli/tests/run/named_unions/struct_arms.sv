// [union-struct-arm] An arm declares its payload in place: `InvalidValue { pos: Int, message: Str }`
// is a tagged arm over a struct of those fields. A binder binds that struct; a name narrowed to the
// arm (and a parameter or `Err` binder of the arm's type) reads its fields.

//--- construct_and_read
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn make(at: Int) -> JsonParseError {
    return InvalidValue { pos: at, message: "bad" }
}

fn describe(e: JsonParseError) -> Str {
    return when e {
        is InvalidValue v { "${v.pos}: ${v.message}" }
        is UnexpectedEnd { "end" }
    }
}

fn main() [use] {
    use StdConsole()
    println(describe(make(3)))
    println(describe(UnexpectedEnd))
}
//= stdout
//= 3: bad
//= end

//--- field_read_on_a_narrowed_name
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn at(e: JsonParseError) -> Int {
    if e is InvalidValue {
        return e.pos
    }
    return -1
}

fn on_param(e: JsonParseError.InvalidValue) -> Int {
    return e.pos + 100
}

fn on_err(r: Result<Int, JsonParseError.InvalidValue>) -> Int {
    return when r {
        is Ok n { n }
        is Err bad { bad.pos }
    }
}

fn main() [use] {
    use StdConsole()
    let e: JsonParseError = InvalidValue { pos: 4, message: "x" }
    println(at(e))
    println(at(UnexpectedEnd))
    let narrowed: JsonParseError = InvalidValue { pos: 5, message: "y" }
    if narrowed is InvalidValue {
        println(on_param(narrowed))
    }
    let bad = InvalidValue { pos: 9, message: "z" }
    let r: Result<Int, JsonParseError.InvalidValue> = Err bad
    println(on_err(r))
    println(on_err(Ok 1))
}
//= stdout
//= 4
//= -1
//= 105
//= 9
//= 1

//--- lift_by_expected_type
import std/throw/

type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn failing(at: Int) -> JsonParseError {
    return InvalidValue { pos: at, message: "from a return" }
}

fn thrower(at: Int) [Throw<JsonParseError>] -> Int {
    throw(InvalidValue { pos: at, message: "thrown" })
}

fn show(e: JsonParseError) -> Str {
    return when e {
        is InvalidValue v { "${v.pos} ${v.message}" }
        is UnexpectedEnd { "end" }
    }
}

fn main() [use] {
    use StdConsole()
    println(show(failing(1)))
    let r = try { thrower(2) }
    println(when r {
        is Ok n { "ok ${n}" }
        is Err e { show(e) }
    })
}
//= stdout
//= 1 from a return
//= 2 thrown

//--- defaults_and_generics
type Page<T> = Empty | Full { items: List<T>, next: Int = 0 }

fn count<T>(p: Page<T>) -> Int {
    return when p {
        is Full f { size(f.items) + f.next }
        is Empty { 0 }
    }
}

fn main() [use] {
    use StdConsole()
    let a: Page<Int> = Full { items: List(1, 2, 3) }
    let b: Page<Int> = Full { items: List(1), next: 10 }
    let c: Page<Int> = Empty
    println(count(a))
    println(count(b))
    println(count(c))
}
//= stdout
//= 3
//= 11
//= 0

//--- mut_struct_arm
type Shapes = Circle { r: Int } | Mut Rect { w: Int, h: Int }

fn widen(s: Shapes) -> None {
    when s {
        is Circle { }
        is Rect r { r.w = r.w + 1 }
    }
}

fn area(s: Shapes) -> Int {
    return when s {
        is Circle c { c.r * c.r * 3 }
        is Rect r { r.w * r.h }
    }
}

fn main() [use] {
    use StdConsole()
    let s: Shapes = Mut Rect { w: 2, h: 5 }
    println(area(s))
    widen(s)
    println(area(s))
}
//= stdout
//= 10
//= 15

//--- derived_eq_to_str_hash
type Token = Done | Word { text: Str, at: Int } : ToStr<self> by auto/, Eq<self> by auto/, Hashed<self> by auto/

fn main() [use] {
    use StdConsole()
    let a: Token = Word { text: "x", at: 1 }
    let b: Token = Word { text: "x", at: 1 }
    let c: Token = Word { text: "x", at: 2 }
    println(a == b)
    println(a == c)
    let d: Token = Done
    println(a == d)
    println(hash(a) == hash(b))
    println("${a}")
    println("${d}")
}
//= stdout
//= true
//= false
//= false
//= true
//= Word { text: x, at: 1 }
//= Done

//--- wire_roundtrip
import std/codec/

type Cmd = Stop | Move { dx: Int, dy: Int }

fn show(c: Cmd) -> Str {
    return when c {
        is Move m { "move ${m.dx} ${m.dy}" }
        is Stop { "stop" }
    }
}

fn back(c: Cmd) -> Str => !c {
    let again = decode<Cmd>(encode(c))
    return if again is Some again_some { show(again_some) } else { "refused" }
}

fn main() [use] {
    use StdConsole()
    println(back(Move { dx: 1, dy: -2 }))
    println(back(Stop))
}
//= stdout
//= move 1 -2
//= stop

//--- recursive_struct_arm
type Tree = Leaf | Node { left: Tree, right: Tree, value: Int }

fn total(t: Tree) -> Int {
    return when t {
        is Leaf { 0 }
        is Node n { total(n.left) + n.value + total(n.right) }
    }
}

fn main() [use] {
    use StdConsole()
    let t: Tree = Node { left: Node { left: Leaf, right: Leaf, value: 1 }, right: Leaf, value: 2 }
    println(total(t))
}
//= stdout
//= 3

//--- recursive_generic_struct_arm
type Tree<T> = Leaf | Node { left: Tree<T>, right: Tree<T>, value: T }

fn total(t: Tree<Int>) -> Int {
    return when t {
        is Leaf { 0 }
        is Node n { total(n.left) + n.value + total(n.right) }
    }
}

fn main() [use] {
    use StdConsole()
    let t: Tree<Int> = Node { left: Node { left: Leaf, right: Leaf, value: 4 }, right: Leaf, value: 5 }
    println(total(t))
}
//= stdout
//= 9

//--- a_plain_tag_literal_beside_a_struct_arm_of_the_same_name
type Plain = Stop | Bad Int
type Fancy = Halt | Bad { pos: Int }

fn pick(p: Plain) -> Int {
    return when p {
        is Bad n { n }
        is Stop { 0 }
    }
}

fn fancy(f: Fancy) -> Int {
    return when f {
        is Bad b { b.pos }
        is Halt { 0 }
    }
}

fn main() [use] {
    use StdConsole()
    println(pick(Plain.Bad 3))
    println(fancy(Fancy.Bad { pos: 4 }))
}
//= stdout
//= 3
//= 4

//--- a_literal_with_no_expected_type_is_the_arm_type
import std/throw/Throw

type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str } : ToStr<self> by auto/, Eq<self> by auto/

fn raise(e: JsonParseError.InvalidValue) [Throw<JsonParseError>] -> None {
    throw(e)
}

fn run() [Throw<JsonParseError>, Console] -> None {
    let err = InvalidValue { pos: 3, message: "bad" }
    println("${err.pos}")
    if err is InvalidValue v {
        println(v.message)
    }
    raise(err)
}

fn main() [use] {
    use StdConsole()
    let r = try { run() }
    println(when r {
        is Ok _ { "ok" }
        is Err e { "${e}" }
    })
}
//= stdout
//= 3
//= bad
//= InvalidValue { pos: 3, message: bad }

//--- a_marked_struct_arm_is_built_and_matched
type Parsed = Done | Bad { at: Int } ?| Fine { text: Str }

fn make(n: Int) -> Parsed {
    if n == 0 {
        return Done
    }
    if n == 1 {
        return Bad { at: 7 }
    }
    return Fine { text: "ok" }
}

fn show(p: Parsed) -> Str {
    return when p {
        is Done { "done" }
        is Bad b { "bad ${b.at}" }
        is Fine f { f.text }
    }
}

fn main() [use] {
    use StdConsole()
    println(show(make(0)))
    println(show(make(1)))
    println(show(make(2)))
}
//= stdout
//= done
//= bad 7
//= ok
