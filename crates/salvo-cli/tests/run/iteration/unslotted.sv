// Unslotted copies of std's walks and consumers (`List<T>`, `It`, `?Next<It, T>`,
// `-> Mut List<proj(xs) T>`, no root slot), over an owned list, a list of
// positions, a walk of an owned list and a walk of a list of positions: on
// Rust a generic body never resolves a `T`, so the callbacks and `?Next`
// fills are built at the call over what the caller holds.

//--- unslotted_iter
// [rs-generic-proj] [rs-iter-place] A walk of the program's own, made by an
// unslotted `iter` copy, written through over a list and over a list of
// positions, by a `for` and stepped by hand.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- iter P")
    if true {
        for p in uiter(hurt) { p.hp = p.hp + 10 }
        let w = uiter(hurt)
        let a = next(w)
        if a is Emitted { a.hp = 50 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- iter O")
    if true {
        for p in uiter(squad) { p.hp = p.hp + 10 }
        let w = uiter(squad)
        let a = next(w)
        if a is Emitted { a.hp = 50 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- iter P
//= bo 7
//= ada 50
//= cy 13
//= -- iter O
//= bo 50
//= ada 60
//= cy 23

//--- unslotted_reversed
// [rs-generic-proj] [rs-iter-place] An unslotted `reversed` copy, written
// through back to front.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

struct URev<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn ureversed<T>(list: List<T>) [] -> Mut URev<T>(list) => list {
    return Mut URev<T> { items: list, at: size(list) - 1 }
}

fn next<T>(p: Mut URev<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at - 1
    return emitted(elem)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- reversed P")
    if true {
        for p in ureversed(hurt) { println(p.name)
            p.hp = p.hp + 1 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- reversed O")
    if true {
        for p in ureversed(squad) { println(p.name)
            p.hp = p.hp + 1 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- reversed P
//= cy
//= ada
//= bo 7
//= ada 2
//= cy 4
//= -- reversed O
//= cy
//= ada
//= bo
//= bo 8
//= ada 3
//= cy 5

//--- unslotted_enumerate
// [rs-generic-proj] [rs-iter-place] An unslotted `enumerate` copy, its pairs
// read.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

struct UEnum<T>(l) : Next<self, Enumerated<T>(l)> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uenumerate<T>(list: List<T>) [] -> Mut UEnum<T>(list) => list {
    return Mut UEnum<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UEnum<T>(?l)) [] -> Emitted Enumerated<T>(?l) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    let index = p.at.copy()
    p.at = p.at + 1
    return emitted(Enumerated<T> { index: index, elem: elem })
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- enumerate O")
    if true {
        for e in uenumerate(squad) { println("${e.index} ${e.elem.name}") }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- enumerate P")
    if true {
        for e in uenumerate(hurt) { println("${e.index} ${e.elem.name}") }
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- enumerate O
//= 0 bo
//= 1 ada
//= 2 cy
//= bo 7
//= ada 1
//= cy 3
//= -- enumerate P
//= 0 ada
//= 1 cy
//= bo 7
//= ada 1
//= cy 3

//--- unslotted_filter
// [rs-generic-proj] [rs-iter-place] Unslotted `filter` copies (the list form
// answering `List<proj(list) T>`, the walk form `List<T>`): read over an
// owned list and its walk, written through over a list of positions and its
// walk.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn ufilter<It canbe linear, T, [E]>(it: Mut It, keep: (T) [E] -> Bool, ?Next<It, T, [E]>) -> Mut List<T> => it: Mut, keep {
    let out: Mut List<T> = Mut List()
    for x in it {
        if keep(x) {
            add(out, x)
        }
    }
    return out
}

fn ufilter<T, [E]>(list: List<T>, keep: (T) [E] -> Bool) -> Mut List<proj(list) T> => list, keep {
    let out: Mut List<proj(list) T> = Mut List()
    for x in list {
        if keep(x) {
            add(out, x)
        }
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- filterr O")
    if true {
        let r = ufilter(squad, (q) -> q.hp < 5)
        for p in r { println(p.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- filterr WO")
    if true {
        let r = ufilter(uiter(squad), (q) -> q.hp < 5)
        for p in r { println(p.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- filter P")
    if true {
        let r = ufilter(hurt, (q) -> q.hp < 5)
        for p in r { p.hp = p.hp + 3 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- filter WP")
    if true {
        let r = ufilter(uiter(hurt), (q) -> q.hp < 5)
        for p in r { p.hp = p.hp + 4 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- filterr O
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- filterr WO
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- filter P
//= bo 7
//= ada 4
//= cy 6
//= -- filter WP
//= bo 7
//= ada 8
//= cy 6

//--- unslotted_map
// [rs-generic-proj] [rs-iter-place] Unslotted `map` copies over lists and
// walks, answering scalars, borrows and the elements themselves.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn umap<It canbe linear, T, U, [E]>(it: Mut It, f: (T) [E] -> U, ?Next<It, T, [E]>) -> Mut List<U> => it: Mut, f {
    let out = Mut List<U>()
    for x in it {
        add(out, f(x))
    }
    return out
}

fn umap<T, U, [E]>(list: List<T>, f: (T) [E] -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- map O")
    if true {
        println("${umap(squad, (q) -> q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- map P")
    if true {
        println("${umap(hurt, (q) -> q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- map WO")
    if true {
        println("${umap(uiter(squad), (q) -> q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- map WP")
    if true {
        println("${umap(uiter(hurt), (q) -> q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapname O")
    if true {
        let r = umap(squad, (q) -> q.name)
        for n in r { println(n) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapname P")
    if true {
        let r = umap(hurt, (q) -> q.name)
        for n in r { println(n) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapname WO")
    if true {
        let r = umap(uiter(squad), (q) -> q.name)
        for n in r { println(n) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapname WP")
    if true {
        let r = umap(uiter(hurt), (q) -> q.name)
        for n in r { println(n) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapview O")
    if true {
        let r = umap(squad, (q) -> q)
        for v in r { println(v.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapview P")
    if true {
        let r = umap(hurt, (q) -> q)
        for v in r { println(v.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapview WO")
    if true {
        let r = umap(uiter(squad), (q) -> q)
        for v in r { println(v.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- mapview WP")
    if true {
        let r = umap(uiter(hurt), (q) -> q)
        for v in r { println(v.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- map O
//= [7, 1, 3]
//= bo 7
//= ada 1
//= cy 3
//= -- map P
//= [1, 3]
//= bo 7
//= ada 1
//= cy 3
//= -- map WO
//= [7, 1, 3]
//= bo 7
//= ada 1
//= cy 3
//= -- map WP
//= [1, 3]
//= bo 7
//= ada 1
//= cy 3
//= -- mapname O
//= bo
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- mapname P
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- mapname WO
//= bo
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- mapname WP
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- mapview O
//= bo
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- mapview P
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- mapview WO
//= bo
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- mapview WP
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3

//--- unslotted_reduce
// [rs-generic-proj] [rs-iter-place] Unslotted `reduce` copies over lists and
// walks.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn ureduce<It canbe linear, T, A, [E]>(it: Mut It, init: A, f: (A, T) [E] -> A, ?Next<It, T, [E]>) -> A => it: Mut, init, f {
    let acc = init
    for x in it {
        acc = f(acc, x)
    }
    return acc
}

fn ureduce<T, A, [E]>(list: List<T>, init: A, f: (A, T) [E] -> A) -> A => list, f, !init {
    let acc = init
    for x in list {
        acc = f(acc, x)
    }
    return acc
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- reduce O")
    if true {
        println("${ureduce(squad, 0, (a, q) -> a + q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- reduce P")
    if true {
        println("${ureduce(hurt, 0, (a, q) -> a + q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- reduce WO")
    if true {
        println("${ureduce(uiter(squad), 0, (a, q) -> a + q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- reduce WP")
    if true {
        println("${ureduce(uiter(hurt), 0, (a, q) -> a + q.hp)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- reduce O
//= 11
//= bo 7
//= ada 1
//= cy 3
//= -- reduce P
//= 4
//= bo 7
//= ada 1
//= cy 3
//= -- reduce WO
//= 11
//= bo 7
//= ada 1
//= cy 3
//= -- reduce WP
//= 4
//= bo 7
//= ada 1
//= cy 3

//--- unslotted_each
// [rs-generic-proj] [rs-iter-place] Unslotted `each` copies with a `(x: Mut
// T)` callback writing the places (a walk over an owned list with a writing
// callback needs a slot: emit data).
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn ueach<It canbe linear, T, [E]>(it: Mut It, f: (x: Mut T) [E] -> None, ?Next<It, Mut T, [E]>) [E] -> None => it: Mut, f {
    for x in it {
        f(x)
    }
}

fn ueach<T, [E]>(list: List<Mut T>, f: (x: Mut T) [E] -> None) [E] -> None => list, f {
    for x in list {
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- each O")
    if true {
        ueach(squad, (p) -> { p.hp = p.hp + 1 })
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- each P")
    if true {
        ueach(hurt, (p) -> { p.hp = p.hp + 2 })
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- each WP")
    if true {
        ueach(uiter(hurt), (p) -> { p.hp = p.hp + 3 })
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- each O
//= bo 8
//= ada 2
//= cy 4
//= -- each P
//= bo 8
//= ada 4
//= cy 6
//= -- each WP
//= bo 8
//= ada 7
//= cy 9

//--- unslotted_to_list
// [rs-generic-proj] [rs-iter-place] Unslotted `to_list` copies.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn uto_list<It canbe linear, T, [E]>(it: Mut It, ?Next<It, T, [E]>) -> Mut List<T> => it: Mut {
    let out: Mut List<T> = Mut List()
    for x in it {
        add(out, x)
    }
    return out
}

fn uto_list<T>(list: List<T>) -> Mut List<proj(list) T> => list {
    let out: Mut List<proj(list) T> = Mut List()
    for x in list {
        add(out, x)
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- to_listr O")
    if true {
        let r = uto_list(squad)
        for p in r { println(p.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- to_listr WO")
    if true {
        let r = uto_list(uiter(squad))
        for p in r { println(p.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- to_list P")
    if true {
        let r = uto_list(hurt)
        for p in r { p.hp = p.hp + 3 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- to_list WP")
    if true {
        let r = uto_list(uiter(hurt))
        for p in r { p.hp = p.hp + 4 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- to_listr O
//= bo
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- to_listr WO
//= bo
//= ada
//= cy
//= bo 7
//= ada 1
//= cy 3
//= -- to_list P
//= bo 7
//= ada 4
//= cy 6
//= -- to_list WP
//= bo 7
//= ada 8
//= cy 10

//--- unslotted_sort_by
// [rs-generic-proj] [rs-iter-place] Unslotted `sort_by` copies (a body of
// `add` and `swap`), read and written through.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn usort_by<T>(list: List<T>, cmp: (T, T) -> Int) -> Mut List<proj(list) T> => list, cmp {
    let out: Mut List<proj(list) T> = Mut List()
    for x in list {
        add(out, x)
    }
    let i = 1
    while i < size(out) {
        let j = i
        while j > 0 && cmp(get(out, j - 1) ?: unreachable!(), get(out, j) ?: unreachable!()) > 0 {
            let _ok = swap(out, j - 1, j)
            j = j - 1
        }
        i = i + 1
    }
    return out
}

fn usort_by<It canbe linear, T, [E]>(it: Mut It, cmp: (T, T) -> Int, ?Next<It, T, [E]>) -> Mut List<T> => it: Mut, cmp {
    let out: Mut List<T> = Mut List()
    for x in it {
        add(out, x)
    }
    let i = 1
    while i < size(out) {
        let j = i
        while j > 0 && cmp(get(out, j - 1) ?: unreachable!(), get(out, j) ?: unreachable!()) > 0 {
            let _ok = swap(out, j - 1, j)
            j = j - 1
        }
        i = i + 1
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- sort_byr O")
    if true {
        let r = usort_by(squad, (a, b) -> b.hp - a.hp)
        for p in r { println(p.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- sort_byr WO")
    if true {
        let r = usort_by(uiter(squad), (a, b) -> b.hp - a.hp)
        for p in r { println(p.name) }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- sort_by P")
    if true {
        let r = usort_by(hurt, (a, b) -> b.hp - a.hp)
        for p in r { println(p.name)
            p.hp = p.hp + 1 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- sort_by WP")
    if true {
        let r = usort_by(uiter(hurt), (a, b) -> b.hp - a.hp)
        for p in r { println(p.name)
            p.hp = p.hp + 1 }
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- sort_byr O
//= bo
//= cy
//= ada
//= bo 7
//= ada 1
//= cy 3
//= -- sort_byr WO
//= bo
//= cy
//= ada
//= bo 7
//= ada 1
//= cy 3
//= -- sort_by P
//= cy
//= ada
//= bo 7
//= ada 2
//= cy 4
//= -- sort_by WP
//= cy
//= ada
//= bo 7
//= ada 3
//= cy 5

//--- unslotted_contains
// [rs-generic-proj] [rs-iter-place] An unslotted `contains` copy over a list
// and a list of positions, given a place.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn ucontains<T>(list: List<T>, elem: T, ?Eq<T>) -> Bool => list, elem {
    for x in list {
        if eq(x, elem) {
            return true
        }
    }
    return false
}

fn ucontains<It canbe linear, T, [E]>(it: Mut It, elem: T, ?Eq<T>, ?Next<It, T, [E]>) -> Bool => it: Mut, elem {
    for x in it {
        if eq(x, elem) {
            return true
        }
    }
    return false
}

fn eq(a: Player, b: Player) -> Bool {
    return a.name == b.name
}


fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- contains O")
    if true {
        let c = get(squad, 2) ?: unreachable!()
        println("${ucontains(squad, c)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- contains P")
    if true {
        let c = get(squad, 2) ?: unreachable!()
        println("${ucontains(hurt, c)}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- contains O
//= true
//= bo 7
//= ada 1
//= cy 3
//= -- contains P
//= true
//= bo 7
//= ada 1
//= cy 3

//--- unslotted_first
// [rs-generic-proj] [rs-iter-place] Unslotted `first` copies: the list form
// a locator (written through), the walk form answering the element.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn ufirst<T>(list: List<T>) -> proj(list) T? => list {
    return get(list, 0)
}

fn ufirst<It canbe linear, T, [E]>(it: Mut It, ?Next<It, T, [E]>) -> T? => it: Mut {
    for x in it {
        return x
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- firstr WO")
    if true {
        let f = ufirst(uiter(squad)) ?: unreachable!()
        println(f.name)
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- first P")
    if true {
        let f = ufirst(hurt) ?: unreachable!()
        f.hp = f.hp + 2
    }
    for p in squad { println("${p.name} ${p.hp}") }
    println("-- first O")
    if true {
        let f = ufirst(squad) ?: unreachable!()
        f.hp = f.hp + 3
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- firstr WO
//= bo
//= bo 7
//= ada 1
//= cy 3
//= -- first P
//= bo 7
//= ada 3
//= cy 3
//= -- first O
//= bo 10
//= ada 3
//= cy 3

//--- unslotted_remove_first
// [rs-generic-proj] [rs-iter-place] An unslotted `remove_first` copy over an
// owned list.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn uremove_first<T canbe linear>(list: Mut List<T>) -> T? => list: Mut {
    return remove_at(list, 0)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    println("-- remove_first O")
    if true {
        let r = uremove_first(squad) ?: unreachable!()
        println(r.name)
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= -- remove_first O
//= bo
//= ada 1
//= cy 3

//--- unslotted_over_two_containers
// [rs-generic-proj] [rs-iter-place] Positions into two lists, each walked,
// mapped and filtered by the unslotted copies: each stays in its own root.
struct Player canbe Mut { name: Str, hp: Int }

struct UIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn uiter<T>(list: List<T>) [] -> Mut UIter<T>(list) => list {
    return Mut UIter<T> { items: list, at: 0 }
}

fn next<T>(p: Mut UIter<T>(?l)) [] -> Emitted (proj(?l) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn umap<It canbe linear, T, U, [E]>(it: Mut It, f: (T) [E] -> U, ?Next<It, T, [E]>) -> Mut List<U> => it: Mut, f {
    let out = Mut List<U>()
    for x in it {
        add(out, f(x))
    }
    return out
}

fn umap<T, U, [E]>(list: List<T>, f: (T) [E] -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn ufilter<It canbe linear, T, [E]>(it: Mut It, keep: (T) [E] -> Bool, ?Next<It, T, [E]>) -> Mut List<T> => it: Mut, keep {
    let out: Mut List<T> = Mut List()
    for x in it {
        if keep(x) {
            add(out, x)
        }
    }
    return out
}

fn ufilter<T, [E]>(list: List<T>, keep: (T) [E] -> Bool) -> Mut List<proj(list) T> => list, keep {
    let out: Mut List<proj(list) T> = Mut List()
    for x in list {
        if keep(x) {
            add(out, x)
        }
    }
    return out
}

fn ueach<It canbe linear, T, [E]>(it: Mut It, f: (x: Mut T) [E] -> None, ?Next<It, Mut T, [E]>) [E] -> None => it: Mut, f {
    for x in it {
        f(x)
    }
}

fn ueach<T, [E]>(list: List<Mut T>, f: (x: Mut T) [E] -> None) [E] -> None => list, f {
    for x in list {
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let red = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 }, Mut Player { name: "cy", hp: 3 })
    let blue = Mut List(Mut Player { name: "di", hp: 9 }, Mut Player { name: "ed", hp: 2 })
    let hurt_red = filter(red, (q) -> q.hp < 5)
    let hurt_blue = filter(blue, (q) -> q.hp < 5)
    ueach(uiter(hurt_blue), (p) -> { p.hp = p.hp + 10 })
    ueach(uiter(hurt_red), (p) -> { p.hp = p.hp + 20 })
    let r = umap(hurt_red, (p) -> p)
    for p in r { println("${p.name} ${p.hp}") }
    let s = ufilter(uiter(hurt_blue), (q) -> q.hp > 5)
    for p in s { p.hp = p.hp + 1000 }
    for p in red { println("red ${p.name} ${p.hp}") }
    for p in blue { println("blue ${p.name} ${p.hp}") }
}
//= stdout
//= ada 21
//= cy 23
//= red ada 21
//= red bo 7
//= red cy 23
//= blue di 9
//= blue ed 1012

//--- unslotted_pairs_over_two_containers
// [rs-generic-proj] A callback handed positions into two lists answers one
// of them: the answers are positions into that one's root.
struct Player canbe Mut { name: Str, hp: Int }

fn upair<T, S, U>(xs: List<T>, ys: List<S>, f: (x: T, y: S) -> U) -> Mut List<U> => xs, ys, f {
    let out = Mut List<U>()
    let i = 0
    while i < size(xs) && i < size(ys) {
        add(out, f(get(xs, i) ?: unreachable!(), get(ys, i) ?: unreachable!()))
        i = i + 1
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let red = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 3 })
    let blue = Mut List(Mut Player { name: "di", hp: 2 })
    let hurt_red = filter(red, (q) -> q.hp < 5)
    let hurt_blue = filter(blue, (q) -> q.hp < 5)
    let r = upair(hurt_red, hurt_blue, (a, b) -> b)
    for p in r { println("${p.name} ${p.hp}") }
}
//= stdout
//= di 2

//--- std_unslotted_over_places
// [rs-generic-proj] [proj-type-arg] std's unslotted `filter` over an owned
// list of `Mut` elements answers places in it, written through; `update`
// over a list of places and `each_mut` over a walk (both keeping a callback
// writing the elements) write the source; `eq` and `contains` over mixed
// values compare each arm's text.
struct Player canbe Mut { name: Str, hp: Int }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 }, Mut Player { name: "cy", hp: 3 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    for p in hurt { p.hp = p.hp + 10 }
    let i = 0
    if i is Idx(hurt) {
        update(hurt, i, (c) -> { c.hp = c.hp + 100 })
    }
    each_mut(iter(squad), (p) -> { p.hp = p.hp + 1 })
    for p in squad { println("${p.name} ${p.hp}") }
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    println(eq(u, w))
    let ms: Mut List<proj(xs) Str | Str> = Mut List()
    add(ms, get(xs, 0) ?: unreachable!())
    add(ms, label(3))
    println(contains(ms, u))
}
//= stdout
//= bo 8
//= ada 112
//= cy 14
//= true
//= true

//--- std_written_lambda_parameter_types
// [proj-type-var] [fn-kept-borrow] A lambda whose parameter type is written
// takes the projection std's unslotted consumers bind `T` to, lent: over an
// owned list, a list of positions and a walk.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let a = map(squad, (pl: Mut Player) -> pl.hp)
    let b = map(hurt, (pl: Mut Player) -> pl.hp)
    let c = map(iter(squad), (pl: Mut Player) -> pl.hp)
    let d = map(iter(squad), (pl: Player) -> pl.hp)
    let e = filter(iter(squad), (pl: Player) -> pl.hp > 1)
    let f = reduce(iter(squad), 0, (acc: Int, pl: Player) -> acc + pl.hp)
    println("${a} ${b} ${c} ${d} ${size(e)} ${f}")
}
//= stdout
//= [7, 1] [1] [7, 1] [7, 1] 1 8

//--- written_apart_writing_callback_writes_the_place
// [proj-type-var] [proj-root-slot] A callback written `(x: Mut T)` beside
// a `List<proj(?root) T>` is given the place, so its writes land in the
// list's root; a read-only `(x: T)` there is given the element.
struct Player canbe Mut { name: Str, hp: Int }

fn lmapw<T, U>(list: Mut List<proj(?root) T>, f: (x: Mut T) -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn lmap<T, U>(list: List<proj(?root) T>, f: (x: T) -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let hps = lmapw(hurt, (p) -> Int {
        p.hp = p.hp + 10
        return p.hp
    })
    let names = lmap(hurt, (p) -> p.name)
    println("${hps} ${names} ${map(squad, (p) -> p.hp)}")
}
//= stdout
//= [11] [ada] [7, 11]

//--- std_map_over_positions_collects_views
// [rs-pos-list] [proj-type-var] std's unslotted `map` over a list of
// positions with a callback answering its element collects views of the
// list's root (refused on Rust while `map` was slotted).
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let views = map(hurt, (p) -> p)
    let names = map(hurt, (p) -> copy(p.name))
    for v in views {
        println(v.name)
    }
    println(size(names))
}
//= stdout
//= ann
//= 1

//--- std_contains_joins_an_element_in_another_root
// [proj-type-var] An element in another root beside a read-only list of
// places joins the list's roots (`T := proj(squad | bench) Mut Player`),
// read for the call; so does a program's own fn answering it.
// BACKENDS: kotlin
// Rust: an element beside a list of positions into another container has
// no position there (rs-generic-proj:shape); `either` answers a projection
// of its parameter's root it does not anchor (rs-loc:returns-non-anchor-handle).
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let bench = Mut List(Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let b = get(bench, 0) ?: unreachable!()
    println("${contains(hurt, b, eq = (x, y) -> x.name == y.name)}")
    println("${index_of(hurt, b, eq = (x, y) -> x.name == y.name) ?: -1}")
    let e = either(hurt, b)
    println(e.name)
}

fn either<T>(list: List<T>, d: T) -> proj(d) T => list, d {
    return d
}
//= stdout
//= true
//= 0
//= ada
