// [union-root] A union generic over a root: `type Text(l) = View (Str in l) | Owned
// Str`, written with the root it views (`Text(xs)`), its projection arm tagged.
// A value of it is built with a tag, read through `when`/`is`, kept in a list or
// a struct field, returned from a fn whose result names the root, and a change
// to the root poisons only the projection arm.

//--- a_text_is_a_view_or_an_owned_string
type Text(l) = View (Str in l) | Owned Str

struct Note(r) { text: Text(r), n: Int }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn pick(xs: List<Str>, i: Int) -> Text(xs) {
    let v = get(xs, i)
    if v is None {
        return Owned label(i)
    }
    let Some v_some = v
    return View v_some
}

fn show(t: Text(?l)) -> Str {
    return when t {
        is View t_view { "view ${t_view} (${size(t_view)})" }
        is Owned t_owned { "owned ${t_owned}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a", "bc")
    let a = pick(xs, 1)
    let b = pick(xs, 7)
    println(show(a))
    println(show(b))
    let all: Mut List<Text(xs)> = Mut List()
    add(all, a)
    add(all, b)
    add(all, View(get(xs, 0) ?: unreachable!()))
    for t in all {
        println(show(t))
    }
    let note = Note { text: pick(xs, 0), n: 3 }
    println("${show(note.text)} ${note.n}")
    let kept: Text(xs) = Owned label(9)
    add(xs, "d")
    // `kept` holds its owned arm: the change to `xs` leaves it readable.
    if kept is Owned {
        println(show(kept))
    }
    println(size(xs))
}
//= stdout
//= view bc (2)
//= owned #7
//= view bc (2)
//= owned #7
//= view a (1)
//= view a (1) 3
//= owned #9
//= 3

//--- a_union_generic_over_an_element_and_a_root
type Either<T>(l) = In (T in l) | Out T

struct P { n: Int }

fn first_or<T>(xs: List<T>, d: T) -> Either<T>(xs) => !d {
    let v = get(xs, 0)
    if v is None {
        return Out d
    }
    let Some v_some = v
    return In v_some
}

fn value(e: Either<P>(?l)) -> Int {
    return when e {
        is In e_in { e_in.n }
        is Out e_out { e_out.n * 100 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let ps = List(P { n: 4 })
    let none = List<P>()
    println(value(first_or(ps, P { n: 1 })))
    println(value(first_or(none, P { n: 2 })))
}
//= stdout
//= 4
//= 200
