// [qual-retype] `place ::= L` is the assignment `place = place :: L`, as
// `x += 1` is `x = x + 1`: one set of rules, whichever way it is written. A
// drop or keep list on the place itself re-types it and writes nothing, so a
// parameter or a field of an immutable value may be re-typed; a written type
// or the bare form converts the place's value and assigns it back, which
// needs a place that can be assigned.

//--- one_reading_for_both_spellings
struct Person canbe Mut {
    name: Str
}

struct H {
    result: Good (Result<Int, Str>) | Bad Str
}

fn read(p: Person) [] -> None => p {}
fn touch(p: Mut Person) [] -> None => p: Mut {}
type Text = Proved NonEmpty Str | Unproved Str | Str
fn texts(n: Int) [] -> Text { return Unproved "" }
// Two provenance claims of this file: std's `Ok Int | Err Str` is `Result<Int, Str>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
type Nested = Good (Result<Int, Str>) | Bad Str
fn nested() [] -> Good (Result<Int, Str>) | Bad Str { return bad("e") }
fn pick() [] -> Int | Str { return 1 }

fn drops_mut(p: Mut Person, q: Mut Person) [] -> None => p: Mut, q: Mut {
    p ::= -Mut
    //~ type[Person]
    type?(p)
    q = q :: -Mut
    //~ type[Person]
    type?(q)
    read(p)
    read(q)
    //~ error[call-resolve:no-overload]
    touch(p)
    //~ error[call-resolve:no-overload]
    touch(q)
}

fn no_collapse() [] -> None {
    let s = texts(1)
    //~ error[qual-retype:missing-arms]
    s ::= Str
    let t = texts(2)
    //~ error[qual-retype:missing-arms]
    t = t :: Str
}

fn a_field_path() [] -> None {
    let h = H { result: nested() }
    if h.result is Good {
        h.result ::= -Good
        //~ type[Result<Int, Str>]
        type?(h.result)
    }
}

fn the_bare_form_forgets_a_narrowing() [] -> None {
    let u = pick()
    if u is Int {
        //~ type[Int]
        type?(u)
        u ::=
        //~ type[Int | Str]
        type?(u)
    }
}

fn places_that_cannot_be_assigned(p: Text, h: H) [] -> None {
    // A drop list writes nothing…
    if h.result is Good {
        h.result ::= -Good
    }
    // …a conversion writes the place, which a parameter and a field of an
    // immutable value refuse.
    //~ error[fn-param-const:assigned]
    //~ error[qual-retype:missing-arms]
    p ::= Str
    //~ error[fn-param-const:assigned]
    p ::=
    //~ error[struct-mut:immutable-field-assign]
    h.result ::= Good (Result<Int, Str>) | Bad Str
}

fn a_keep_list_re_types_too(p: Mut Person) [] -> None => p: Mut {
    p ::= Person
    //~ type[Person]
    type?(p)
}

fn a_constant() [] -> None {
    const s = Mut Str("a")
    s ::= -Mut
    //~ type[Str]
    type?(s)
    const u = pick()
    //~ error[let-const:assigned]
    u ::= Int | Str
}

fn an_element_is_assigned() [] -> None {
    // A list of qualifiers on what is no narrowable place converts and
    // writes back, as any assignment of the value.
    let xs = array_of<Text>(Unproved "")
    //~ error[qual-retype:missing-arms]
    xs[0] ::= Str
}

fn a_written_type_is_reported_once() [] -> None {
    let x = "a"
    //~ error[qual-value-arg:type-arg-count]
    x ::= List
}

type IntOrStr = Int | Str

//--- through_a_pick
struct Person canbe Mut {
    name: Str
}

struct Holder canbe Mut {
    p: Mut Person
}

// A pick is no place to re-type: `::=` through one is refused once…
fn lowered(b: Mut Holder?) [] -> None => b: Mut {
    //~ error[op-assign:not-a-place]
    (b ?: unreachable!()).p ::= -Mut
}

// …while the written form writes through the first pick, as any write
// through one does, and its second pick is a pick of its own.
fn written(b: Mut Holder?) [] -> None => b: Mut {
    //~ error[op-elvis:single-arm]
    (b ?: unreachable!()).p = (b ?: unreachable!()).p :: -Mut
}
