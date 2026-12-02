// std's adaptors declare their sources' roots, the iterator's own apart
// from its elements' (`Filtering<It, T, [E]>(i, e)`), and their members are
// handed them per call: a loop over an adaptor writes through the places it
// hands out, on both backends. A struct of the program's own with the same
// declared roots is rendered the same way, by its signature.

//--- writes_through_every_adaptor
// [proj-struct-rooted-field] [rs-slot-root] Each adaptor over a list of the
// program's own and over a list of positions in it (two roots apart: `hurt`
// and `squad`), and two chained.
struct Player canbe Mut { name: Str, hp: Int }

fn show(squad: List<Mut Player>) [Console] -> None {
    let line = ""
    for p in iter(squad) {
        line = "${line}${p.name}${p.hp} "
    }
    println(line)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 7 }, Mut Player { name: "c", hp: 1 }, Mut Player { name: "d", hp: 2 })
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
    show(squad)
    let hurt = filter(squad, (q) -> q.name != "b")
    for p in filtering(iter(hurt), (q) -> q.name != "c") {
        p.hp = p.hp + 1
    }
    show(squad)
    for h in mapping(iter(squad), (q) -> q.hp) {
        println("${h}")
    }
    let hurt2 = filter(squad, (q) -> q.name != "b")
    for p in skipping(iter(hurt2), 1) {
        p.hp = 5
    }
    show(squad)
    for p in taking(iter(squad), 2) {
        p.hp = 0
    }
    for p in taking_while(iter(squad), (q) -> q.hp < 1) {
        p.hp = 4
    }
    for p in skipping_while(iter(squad), (q) -> q.hp < 5) {
        p.hp = 6
    }
    show(squad)
    for p in taking(filtering(iter(squad), (q) -> q.hp > 4), 2) {
        p.hp = 9
    }
    show(squad)
    let hurt4 = filter(squad, (q) -> q.name != "a")
    for p in taking_while(iter(hurt4), (q) -> q.hp < 5) {
        p.hp = 1
    }
    show(squad)
    let hurt5 = filter(squad, (q) -> q.name != "a")
    for p in skipping_while(iter(hurt5), (q) -> q.hp < 2) {
        p.hp = 8
    }
    show(squad)
    let hurt6 = filter(squad, (q) -> q.name != "a")
    for p in taking(iter(hurt6), 1) {
        p.hp = 7
    }
    show(squad)
}
//= stdout
//= a10 b7 c10 d10 
//= a11 b7 c10 d11 
//= 11
//= 7
//= 10
//= 11
//= a11 b7 c5 d5 
//= a4 b4 c6 d6 
//= a4 b4 c9 d9 
//= a4 b1 c9 d9 
//= a4 b1 c8 d8 
//= a4 b7 c8 d8 

//--- a_programs_own_adaptor_declaring_its_roots
// [proj-struct-rooted-field] [rs-slot-root] An adaptor written as std's are:
// a field typed `It(i)`, fn fields over `T in e`, members taking `(?i,
// ?e)`. Written through over a list and over a list of positions.
struct Player canbe Mut { name: Str, hp: Int }

struct Picking<It canbe linear, T, [E]>(i, e) : Next<self, T in e, [E]> canbe Mut {
    src: It(i)
    step: (s: Mut It(i)) [E] -> Emitted (T in e) | Finished
    keep: (x: T in e) [E] -> Bool
}

fn next<It canbe linear, T, [E]>(t: Mut Picking<It, T, [E]>(?i, ?e)) [E] -> Emitted (T in ?e) | Finished => t: Mut {
    let step = t.step
    let keep = t.keep
    let x = step(t.src)
    while x is Emitted {
        if keep(x) {
            return emitted(x)
        }
        x = step(t.src)
    }
    return finished()
}

fn picking<It canbe linear, T, [E]>(
    it: It(?i),
    keep: (x: T in ?e) [E] -> Bool,
    ?Next<It, T in ?e, [E]>
) [] -> Mut Picking<It, T, [E]>(?i, ?e) => !it, !keep {
    return Mut Picking<It, T, [E]>(i, e) { src: it, step: copy(next), keep: keep }
}

fn detach<It canbe linear, T, [E]>(it: Picking<It, T, [E]>(?i, ?e)) [] -> It(?i) => !it {
    return it.src
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 7 }, Mut Player { name: "c", hp: 1 })
    for p in picking(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
    let hurt = filter(squad, (q) -> q.name != "a")
    for p in picking(iter(hurt), (q) -> q.hp > 8) {
        p.hp = p.hp + 1
    }
    for x in picking(iter(List(1, 2, 3, 4)), (x) -> x % 2 == 0) {
        println("${x}")
    }
    for p in iter(squad) {
        println("${p.name} ${p.hp}")
    }
}
//= stdout
//= 2
//= 4
//= a 10
//= b 7
//= c 11

//--- the_identity_mapping_writes_through_the_sources_places
// [proj-struct-rooted-field] [rs-slot-root] `mapping`'s result is in a root
// of its own (`Mapping<It, T, U, [E]>(i, e, u)`): the identity mapping binds
// it to the elements' root, so the loop writes through the source's places,
// over a list of the program's own, over a list of positions in it (two
// roots apart, `hurt` and `squad`), and chained; a mapping answering a
// scalar or a copy binds it `None`, its elements the loop's own.
struct Player canbe Mut { name: Str, hp: Int }

fn show(squad: List<Mut Player>) [Console] -> None {
    for p in squad {
        println("${p.name} ${p.hp}")
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 7 }, Mut Player { name: "c", hp: 3 })
    for p in mapping(iter(squad), (q) -> q) {
        p.hp = p.hp + 1
    }
    show(squad)
    let hurt = filter(squad, (q) -> q.name != "b")
    for p in mapping(iter(hurt), (q) -> q) {
        p.hp = 5
    }
    show(squad)
    for p in filtering(mapping(iter(squad), (q) -> q), (q) -> q.hp > 5) {
        p.hp = 0
    }
    show(squad)
    for h in mapping(iter(squad), (q) -> q.hp) {
        println("${h}")
    }
    for p in mapping(iter(squad), (q) -> copy(q)) {
        p.hp = 99
    }
    show(squad)
    for n in mapping(iter(squad), (q) -> q.name) {
        println(n)
    }
    let words = List("x", "y")
    for w in mapping(iter(words), (w) -> w) {
        println(w)
    }
}
//= stdout
//= a 2
//= b 8
//= c 4
//= a 5
//= b 8
//= c 5
//= a 5
//= b 0
//= c 5
//= 5
//= 0
//= 5
//= a 5
//= b 0
//= c 5
//= a
//= b
//= c
//= x
//= y

//--- a_mapping_answering_places_of_another_list
// [rs-root-bundle] A mapping whose answers are in another list than its
// elements hands its fns two roots: on Rust, one bundle per call, the tuple
// of the two, unpacked by the closures the caller writes, handed on by the
// generic fns it passes through (a program's own `walk`, std's `count`,
// `filtering`, `taking`), and widened to three under a second mapping.
struct Player canbe Mut { name: Str, hp: Int }

fn walk<It, T, [E]>(it: Mut It(?i), f: (x: T) [E] -> None, ?Next<It, T in ?e, [E]>) [E] -> None => it: Mut {
    for x in it {
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 0 })
    let bench = List(Player { name: "z", hp: 9 }, Player { name: "y", hp: 8 })
    let team = List(Player { name: "t", hp: 4 })
    let b0 = get(bench, 0) ?: return
    let t0 = get(team, 0) ?: return
    for p in mapping(iter(squad), (q) -> b0) {
        println(p.name)
    }
    for p in mapping(iter(squad), (q) -> get(bench, q.hp) ?: q) {
        println(p.name)
    }
    println("${count(mapping(iter(squad), (q) -> b0))}")
    for p in filtering(mapping(iter(squad), (q) -> b0), (p) -> p.hp > 3) {
        println("${p.name} ${p.hp}")
    }
    for p in mapping(mapping(iter(squad), (q) -> b0), (p) -> t0) {
        println(p.name)
    }
    walk(mapping(iter(squad), (q) -> b0), (p) -> { println("walked ${p.name}") })
    walk(taking(mapping(iter(squad), (q) -> b0), 1), (p) -> { println("took ${p.name}") })
}
//= stdout
//= z
//= z
//= y
//= z
//= 2
//= z 9
//= z 9
//= t
//= t
//= walked z
//= walked z
//= took z

//--- a_programs_own_adaptor_answering_places_of_another_list
// [rs-root-bundle] The same with a struct of the program's own declaring
// three roots, its answers in a root of their own: walked by `for` and by a
// generic fn of the program's.
struct Player canbe Mut { name: Str, hp: Int }

struct Swapping<It, T, U, [E]>(i, e, u) : Next<self, U in u, [E]> canbe Mut {
    src: It(i)
    step: (s: Mut It(i)) [E] -> Emitted (T in e) | Finished
    swap: (x: T in e) [E] -> U in u
}

fn next<It, T, U, [E]>(s: Mut Swapping<It, T, U, [E]>(?i, ?e, ?u)) [E] -> Emitted (U in ?u) | Finished => s: Mut {
    let step = s.step
    let x = step(s.src)
    if x is Finished {
        return finished()
    }
    let swap = s.swap
    return emitted(swap(x))
}

fn swapping<It, T, U, [E]>(it: It(?i), swap: (x: T in ?e) [E] -> U in ?u, ?Next<It, T in ?e, [E]>) [] -> Mut Swapping<It, T, U, [E]>(?i, ?e, ?u) => !it, !swap {
    return Mut Swapping<It, T, U, [E]>(i, e, u) { src: it, step: copy(next), swap: swap }
}

fn names<It, T, [E]>(it: Mut It(?i), f: (x: T) [E] -> Str, ?Next<It, T in ?e, [E]>) [E] -> Str => it: Mut {
    let out = ""
    for x in it {
        out = "${out}${f(x)}"
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let squad = List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 0 })
    let bench = List(Player { name: "z", hp: 9 }, Player { name: "y", hp: 8 })
    for p in swapping(iter(squad), (q) -> get(bench, q.hp) ?: q) {
        println(p.name)
    }
    println(names(swapping(iter(squad), (q) -> get(bench, q.hp) ?: q), (p) -> p.name))
}
//= stdout
//= y
//= z
//= yz

//--- a_bundle_of_several_roots_beside_other_captures
// [rs-root-bundle] Beside the bundle's roots, a callback reads a place of
// a list outside it (`t0` in `team`, captured as before), a closure a
// struct keeps reads the place a mapping's bundle holds as a position
// (`b0`, a copy of it), and a mapping's answers lie in a struct's field
// (`club.members`, the root `club`).
struct Player canbe Mut { name: Str, hp: Int }
struct Club { members: List<Player> }
struct Counter { f: (n: Int) -> Int }

fn main() [use] {
    use StdConsole()
    let squad = List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 0 })
    let bench = List(Player { name: "z", hp: 9 })
    let team = List(Player { name: "t", hp: 4 })
    let club = Club { members: List(Player { name: "c", hp: 2 }) }
    let b0 = get(bench, 0) ?: return
    let t0 = get(team, 0) ?: return
    let c = Counter { f: (n) -> b0.hp + n }
    for p in filtering(mapping(iter(squad), (q) -> b0), (p) -> p.hp > t0.hp) {
        println(p.name)
    }
    println("${t0.name} ${size(team)}")
    let f = c.f
    println("${f(1)} ${size(bench)} ${b0.name}")
    for p in mapping(iter(squad), (q) -> get(club.members, q.hp) ?: q) {
        println(p.name)
    }
}
//= stdout
//= z
//= z
//= t 1
//= 10 1 z
//= a
//= c

//--- a_programs_own_rootless_adaptor_reads_on_kotlin
// [rs-generic-proj] An adaptor declaring no roots, its fields keeping fn
// values over the source: read through on Kotlin.
// BACKENDS: kotlin
// Rust: the call keeps a `'static` fn value over an iterator holding the
// caller's places, `rs-generic-proj:shape` (emit data
// `iteration/rooted_adaptors.sv`).
struct Player canbe Mut { name: Str, hp: Int }

struct Sifting<It canbe linear, T, [E]> : Next<self, T, [E]> canbe Mut {
    src: It
    step: (s: Mut It) [E] -> Emitted T | Finished
    keep: (x: T) [E] -> Bool
}

fn next<It canbe linear, T, [E]>(t: Mut Sifting<It, T, [E]>) [E] -> Emitted T | Finished => t: Mut {
    let step = t.step
    let keep = t.keep
    let x = step(t.src)
    while x is Emitted {
        if keep(x) {
            return emitted(x)
        }
        x = step(t.src)
    }
    return finished()
}

fn sifting<It canbe linear, T, [E]>(it: It, keep: (x: T) [E] -> Bool, ?Next<It, T, [E]>) [] -> Mut Sifting<It, T, [E]> => !it, !keep {
    return Mut Sifting<It, T, [E]> { src: it, step: copy(next), keep: keep }
}

fn detach<It canbe linear, T, [E]>(it: Sifting<It, T, [E]>) [] -> It => !it {
    return it.src
}

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2, 3, 4)
    for x in sifting(iter(xs), (x) -> x > 2) {
        println("${x}")
    }
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 7 })
    for p in sifting(iter(squad), (q) -> q.hp < 5) {
        println(p.name)
    }
}
//= stdout
//= 3
//= 4
//= a

//--- a_programs_own_adaptor_with_a_fn_field_over_its_element_read_by_a_generic
// [rs-root-bundle] The adaptor above with a field over the element itself
// (`label: (x: T)`), called by a generic fn handed the adaptor and an
// element: the checker binds no slot there (the result names none), and the
// adaptor holds `T` as the projection it was built over (`T = &Player` on
// Rust), so the call spells that, the element is lent as its borrow and the
// closure takes it so.
struct Player canbe Mut { name: Str, hp: Int }

struct Swapping<It, T, U, [E]>(i, e, u) : Next<self, U in u, [E]> canbe Mut {
    src: It(i)
    step: (s: Mut It(i)) [E] -> Emitted (T in e) | Finished
    swap: (x: T in e) [E] -> U in u
    label: (x: T) [E] -> Str
}

fn next<It, T, U, [E]>(s: Mut Swapping<It, T, U, [E]>(?i, ?e, ?u)) [E] -> Emitted (U in ?u) | Finished => s: Mut {
    let step = s.step
    let x = step(s.src)
    if x is Finished {
        return finished()
    }
    let swap = s.swap
    return emitted(swap(x))
}

fn swapping<It, T, U, [E]>(it: It(?i), swap: (x: T in ?e) [E] -> U in ?u, label: (x: T) [E] -> Str, ?Next<It, T in ?e, [E]>) [] -> Mut Swapping<It, T, U, [E]>(?i, ?e, ?u) => !it, !swap, !label {
    return Mut Swapping<It, T, U, [E]>(i, e, u) { src: it, step: copy(next), swap: swap, label: label }
}

fn name_of<It, T, U, [E]>(s: Swapping<It, T, U, [E]>(?i, ?e, ?u), x: T) [E] -> Str => s, x {
    let l = s.label
    return l(x)
}

fn main() [use] {
    use StdConsole()
    let squad = List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 0 })
    let bench = List(Player { name: "z", hp: 9 }, Player { name: "y", hp: 8 })
    let p0 = get(squad, 0) ?: return
    println(name_of(swapping(iter(squad), (q) -> get(bench, q.hp) ?: q, (p) -> p.name), p0))
    for p in swapping(iter(squad), (q) -> get(bench, q.hp) ?: q, (p) -> "${p.name}!") {
        println(p.name)
    }
}
//= stdout
//= a
//= y
//= z
