// [binder-projection] An `is T name` binder of a `Mut` arm is a projection of its subject's payload
// (`Mut T in subject`): a write through it lands in the subject, and the subject stays usable
// between the writes. On Rust each use of the binder is the arm matched again at that use, so no
// `&mut` of the subject is held across a read of it.

//--- binder_writes_field_through_mut_arm_param_and_the_subject_stays_usable
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn show(s: Shapes) [use] -> None {
    use StdConsole()
    if s is Circle c { println("circle ${c.r}") }
    if s is Square q { println("square ${q.side}") }
}

fn grow(s: Shapes) [use] -> None {
    use StdConsole()
    if s is Circle c {
        c.r = c.r + 1
        show(s)
        c.r = c.r + 1
        show(s)
    }
    if s is Square q {
        q.side = q.side * 2
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes = Mut Circle { r: 1 }
    grow(a)
    show(a)
    let b: Shapes = Mut Square { side: 4 }
    grow(b)
    show(b)
}
//= stdout
//= circle 2
//= circle 3
//= circle 3
//= square 8

//--- binder_over_a_field_subject_is_handed_whole_to_a_callee
struct Counter canbe Mut { n: Int }
struct Other canbe Mut { name: Str }
type Slot = Mut Counter | Mut Other

struct Holder canbe Mut { slot: Slot, tag: Int }

fn bump(c: Mut Counter) -> None {
    c.n = c.n + 10
}

fn on_field(h: Mut Holder) -> None {
    if h.slot is Counter c {
        c.n = 5
        c.n = c.n + h.tag
        bump(c)
    }
}

fn show(s: Slot) [use] -> None {
    use StdConsole()
    if s is Counter c { println("counter ${c.n}") }
    if s is Other o { println("other ${o.name}") }
}

fn exclaim(s: Slot) -> None {
    if s is Other o {
        o.name = "${o.name}!"
    }
}

fn main() [use] -> None {
    use StdConsole()
    let h = Mut Holder { slot: Mut Counter { n: 1 }, tag: 3 }
    on_field(h)
    show(h.slot)
    let o: Slot = Mut Other { name: "x" }
    exclaim(o)
    exclaim(o)
    show(o)
}
//= stdout
//= counter 18
//= other x!!

//--- binder_in_a_loop_over_a_kept_parameter
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn show(s: Shapes) [use] -> None {
    use StdConsole()
    if s is Circle c { println("circle ${c.r}") }
    if s is Square q { println("square ${q.side}") }
}

fn tick(s: Shapes) [use] -> None {
    let i = 0
    while i < 3 {
        if s is Circle d {
            d.r = d.r + i
            show(s)
            d.r = d.r + 1
        }
        i++
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes = Mut Circle { r: 1 }
    tick(a)
    show(a)
}
//= stdout
//= circle 1
//= circle 3
//= circle 6
//= circle 7

//--- write_through_a_recursive_arm_and_an_optional_subject
struct Node canbe Mut { kids: Mut List<Tree>, n: Int }
type Tree = Leaf | Mut Node

struct Counter canbe Mut { n: Int }
type Maybe = Mut Counter | Empty

fn grow(t: Tree) -> None {
    if t is Node nd {
        nd.n = nd.n + 1
        nd.n = nd.n + 1
    }
}

fn opt(o: Maybe?) -> None {
    if o is Counter c {
        c.n = c.n + 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    let t: Tree = Mut Node { kids: Mut List(), n: 0 }
    grow(t)
    if t is Node nd { println("${nd.n}") }
    let m: Maybe? = Mut Counter { n: 1 }
    opt(m)
    if m is Counter c { println("${c.n}") }
}
//= stdout
//= 2
//= 2
