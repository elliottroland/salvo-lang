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
// a field typed `It(i)`, fn fields over `proj(e) T`, members taking `(?i,
// ?e)`. Written through over a list and over a list of positions.
struct Player canbe Mut { name: Str, hp: Int }

struct Picking<It canbe linear, T, [E]>(i, e) : Next<self, proj(e) T, [E]> canbe Mut {
    src: It(i)
    step: (s: Mut It(i)) [E] -> Emitted (proj(e) T) | Finished
    keep: (x: proj(e) T) [E] -> Bool
}

fn next<It canbe linear, T, [E]>(t: Mut Picking<It, T, [E]>(?i, ?e)) [E] -> Emitted (proj(?e) T) | Finished => t: Mut {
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
    keep: (x: proj(?e) T) [E] -> Bool,
    ?Next<It, proj(?e) T, [E]>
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
