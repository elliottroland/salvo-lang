// [let-const] `const x = …` is a `let` whose names cannot be reassigned:
// assignment, a step, a compound assignment and a tuple assignment naming
// one are refused. The value's own `Mut` is untouched.

//--- every_rebinding_form_is_refused
fn main() -> None {
    const x = 1
    //~ error[let-const:assigned]
    x = 2
    //~ error[let-const:assigned]
    x++
    //~ error[let-const:assigned]
    ++x
    //~ error[let-const:assigned]
    x += 1
    let y = 0
    //~ error[let-const:assigned]
    (x, y) = (3, 4)
    const n: Int = 5
    //~ error[let-const:assigned]
    n -= 1
    let _r = x + y + n
}

//--- destructured_names_are_constant_too
struct Pair { a: Int, b: Str }

fn main() -> None {
    const (a, b) = (1, "x")
    //~ error[let-const:assigned]
    a = 2
    //~ error[let-const:assigned]
    //~ error[let-const:assigned]
    (a, b) = (3, "y")
    const { a: first, b: second } = Pair { a: 1, b: "z" }
    //~ error[let-const:assigned]
    first++
    //~ error[let-const:assigned]
    second = "w"
    let _r = "${a} ${b} ${first} ${second}"
}

//--- a_mut_value_stays_writable
struct Player canbe Mut { hp: Int, name: Str }

fn render(xs: List<Int>) -> Str {
    const str = Mut Str("[")
    for x in xs {
        str.append("${x}")
    }
    str.append("]")
    return str
}

fn main() -> None {
    const p = Mut Player { hp: 3, name: "a" }
    p.hp = 1
    p.hp++
    p.(hp, name) = (2, "b")
    const xs = Mut List<Int>()
    xs.add(1)
    let _r = "${render(xs)} ${p.hp}"
}

//--- a_let_stays_reassignable_and_shadowing_is_as_for_let
fn main() -> None {
    let x = 1
    x = 2
    const y = x
    //~ error[var-no-shadow:already-declared]
    let y = 3
    let _r = x + y
}

//--- a_lambda_cannot_reassign_a_captured_const
fn apply(f: () -> None) -> None {
    f()
}

fn main() -> None {
    const total = 0
    //~ error[let-const:assigned]
    apply(() -> { total = 1 })
    let _r = total
}

//--- narrowing_and_loops_see_a_const_as_a_let
fn pick(i: Int) -> Int? {
    if i > 0 {
        return i
    }
    return None
}

fn main() -> None {
    for i in List(1, 2) {
        const o = pick(i)
        if o is Int {
            //~ type[Int]
            type?(o)
        }
    }
    // The constant root is still a type: `Str in const`.
    const s: Str in const = "lit"
    let _r = s
}

//--- a_step_in_a_condition_is_refused
fn main() -> None {
    const x = 0
    //~ error[let-const:assigned]
    while ++x < 3 {
    }
    let _r = x
}

//--- a_mistyped_assignment_reports_only_the_mismatch
fn main() -> None {
    const x = 1
    //~ error[var-no-widen:assign-mismatch]
    x = "s"
    let _r = x
}

//--- retyping_a_const_writes_nothing
struct Person canbe Mut { name: Str }

fn read(p: Person) -> None {}
fn touch(p: Mut Person) -> None {}

fn main() -> None {
    const p = Mut Person { name: "a" }
    touch(p)
    p ::= -Mut
    read(p)
}

//--- a_const_in_a_handler_member_or_an_iter_fn_body
effect Count {
    fn count(n: Int) -> Int
}

handler Counting() for Count {
    fn count(n: Int) -> Int {
        const m = n + 1
        //~ error[let-const:assigned]
        m = 2
        return m
    }
}

iter fn upto(n: Int) -> Emitted Int | Finished {
    state UptoIter {
        at: Int = 0
    }
    const limit = n
    if at >= limit {
        return finished()
    }
    //~ error[let-const:assigned]
    limit = 0
    at = at + 1
    return emitted(at)
}
