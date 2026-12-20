// Roots written on a result's nested positions: what a result that holds
// borrows lends [proj-infer] [proj-anywhere] [proj-type-arg].

//--- a_nested_root_names_the_lend
// [proj-infer] `-> Mut List<T in list>` lends `list` only: a change to
// what the predicate captured leaves the result standing, and a change to
// `list` poisons it.
fn keep<T>(list: List<T>, k: (T) -> Bool) -> Mut List<T in list> {
    return filter(list, k)
}

fn main() [use] {
    use StdConsole()
    let words = Mut List("a", "bb", "ccc")
    let limits = Mut List(1)
    let long = keep(words, (s) -> size(s) > size(limits))
    add(limits, 2)
    //~ type[Mut List<Str in words>]
    type?(long)
    println(size(long))
    add(words, "dddd")
    //~ error[fate-poison:shared-root]
    println(size(long))
}

//--- two_roots_on_two_positions
// [proj-infer] [fate-position] A tuple position per root: the result lends
// both, and a change to one root poisons its own positions only. After a
// change to `tags` the `.0` of every pair stands, read off an element or
// bound before; the `.1`s and every use of the whole list are poisoned.
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(T in xs, U in ys)> {
    let out: Mut List<(T in xs, U in ys)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let Some y_some = y
        let pair: (T in xs, U in ys) = (x, y_some)
        add(out, pair)
        i = i + 1
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let names = Mut List("ada", "bo")
    let tags = Mut List("x", "y")
    let pairs = zip(names, tags)
    for p in pairs {
        println("${p.0} ${p.1}")
    }
    let first = get(pairs, 0) ?: unreachable!()
    let name = first.0
    let tag = first.1
    let (n, t) = first
    add(tags, "z")
    println(first.0)
    println(name)
    println(n)
    //~ error[fate-poison:shared-root]
    println(first.1)
    //~ error[fate-poison:shared-root]
    println(tag)
    //~ error[fate-poison:shared-root]
    println(t)
    //~ error[fate-poison:shared-root]
    println(size(pairs))
    let again = zip(names, tags)
    add(names, "cy")
    //~ error[fate-poison:shared-root]
    println(size(again))
}

//--- a_loop_element_of_a_zip_answers_per_position
// [fate-position] The element of a list of pairs holds each root at its own
// position: a change to `tags` in the body leaves the element's `.0`.
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(T in xs, U in ys)> {
    let out: Mut List<(T in xs, U in ys)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let Some y_some = y
        let pair: (T in xs, U in ys) = (x, y_some)
        add(out, pair)
        i = i + 1
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let names = Mut List("ada", "bo")
    let tags = Mut List("x", "y")
    for p in zip(names, tags) {
        add(tags, "z")
        println(p.0)
    }
    for p in zip(names, tags) {
        add(tags, "w")
        //~ error[fate-poison:shared-root]
        println(p.1)
    }
    for p in zip(names, tags) {
        if p.1 is Str tag {
            add(tags, "v")
            println(p.0)
            //~ error[fate-poison:shared-root]
            println(tag)
        }
    }
}

//--- a_root_must_cover_what_the_body_lends
// [proj-infer] The written roots are checked against the body.
//~ error[proj-infer:lends-disagree]
fn mixed<T>(a: List<T>, b: List<T>) -> Mut List<T in a> {
    return filter(b, (x) -> true)
}

// [call-over] An `over` call lends what its written call does, and its
// `else` block what its tail does.
fn Int.pick_from<T>(k: Int, a: List<T>) -> Mut List<T in a> {
    return filter(a, (x) -> true)
}
fn Str.pick_from<T>(k: Str, a: List<T>) -> Mut List<T in a> {
    return filter(a, (x) -> true)
}

fn carved<T>(k: Int | Str | None, a: List<T>) -> Mut List<T in a> {
    return pick_from(k, a) over Int | Str else { filter(a, (x) -> true) }
}

//~ error[proj-infer:lends-disagree]
fn carved_else<T>(k: Int | Str | None, a: List<T>, b: List<T>) -> Mut List<T in a> {
    return pick_from(k, a) over Int | Str else { filter(b, (x) -> true) }
}

type IntOrStr = Int | Str

//--- a_root_names_a_kept_parameter
// [proj-infer] A root names a parameter, and a kept one.
//~ error[proj-infer:not-a-param]
fn nowhere<T>(a: List<T>) -> Mut List<T in z> {
    return filter(a, (x) -> true)
}

//~ error[proj-infer:consumed-and-projected]
fn gone<T>(a: List<T>) -> Mut List<T in a> => !a {
    return Mut List()
}

//--- a_rootless_struct_type_argument_stays_refused
// [proj-type-arg] A `proj` type argument on a user struct is a declared
// borrow when it names its root; without one it is refused.
struct Box<T> { value: T }

//~ error[proj-type:rootless]
fn boxed(xs: List<Str>) -> Box<Str in _> {
    //~ error[proj-consume:moved]
    return Box { value: get(xs, 0) ?: unreachable!() }
}

//--- a_slot_alone_in_a_struct_type_argument_stays_refused
// [proj-type-arg] [proj-root-slot] A slot alone over a concrete element of
// a user struct's type argument names no root the struct is checked
// against, as a rootless one names none: refused, in a parameter and in a
// result. A type variable's own slot (`Box<T in ?r>`) says what binds
// `T`, and is no projection here.
struct Box<T> { value: T }

//~ error[proj-infer:struct-type-arg]
fn unbox(b: Box<Str in ?r>) -> Int {
    return 0
}

//~ error[proj-infer:struct-type-arg]
fn boxed(xs: List<Str in ?r>) -> Box<Str in ?r> {
    return Box { value: get(xs, 0) ?: unreachable!() }
}

fn rebox<T>(b: Box<T in ?r>) -> Int {
    return 0
}

//--- a_rooted_struct_type_argument_lends_its_root
// [proj-type-arg] [proj-root-slot] `Box<Str in xs>` lends `xs`: a
// shape change of `xs` poisons the box.
struct Box<T> { value: T }

fn boxed(xs: List<Str>) -> Box<Str in xs> {
    return Box { value: get(xs, 0) ?: unreachable!() }
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a")
    let b = boxed(xs)
    println(b.value)
    add(xs, "b")
    //~ error[fate-poison:shared-root]
    println(b.value)
}

//--- an_iterators_view_element_takes_the_default
// [iter-yield-proj] `enumerate`'s `next` names no root: its element borrows
// from the iterator, so a change to the list poisons a live pair.
fn main() [use] {
    use StdConsole()
    let xs = Mut List("a", "b")
    for e in enumerate(xs) {
        println("${e.index} ${e.elem}")
    }
    let it = enumerate(xs)
    add(xs, "c")
    //~ error[fate-poison:shared-root]
    for e in it {
        println(e.elem)
    }
}
