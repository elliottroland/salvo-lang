// Unslotted walks and consumers on Rust ([rs-generic-proj], [rs-iter-place]):
// what they render, and what stays refused. The programs run in run data
// `iteration/unslotted.sv`.

//--- an_unslotted_walk_of_an_owned_list_is_detached_and_copies_nothing
// [rs-iter-place] A walk made by an unslotted maker (`uiter(list: List<T>) ->
// Mut UIter<T>(list)`) is recognised by its signature: over a list it owns
// the elements of, held detached, each step made over the list for the step
// only; nothing of the list is copied.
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
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    for p in uiter(squad) { p.hp = p.hp + 10 }
    //~ emits: crate::UIter { items: &__nil1__, at: __w_.at }
    //~ !emits: (0..squad.len())
    println("${size(squad)}")
}

//--- an_unslotted_walk_of_a_list_of_positions_walks_the_positions
// [rs-iter-place] Over a list of positions the unslotted maker walks the
// positions, at `T := usize`.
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
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    for p in uiter(hurt) { p.hp = p.hp + 10 }
    //~ emits: crate::uiter::<usize>(&hurt)
}

//--- an_unslotted_consumer_over_a_walk_of_positions_copies_each_step_out
// [rs-generic-proj] [rs-iter-place] An unslotted `?Next` consumer given a
// walk of a list of positions: its `T` is the position, its fill steps the
// walk and copies the position out, and its callback, built at the call,
// writes through it into the root it captures.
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
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    ueach(uiter(hurt), (p) -> { p.hp = 1 })
    //~ emits: &mut |__p0_, __p1_| { let __s_ = crate::next(&mut (*__p1_)); match __s_ { crate::unions::Union2::U1(__e_) => crate::unions::Union2::U1(*__e_), crate::unions::Union2::U2(__f_) => crate::unions::Union2::U2(__f_) } }
    //~ emits: crate::ueach__It_Fn_::<_, usize, ()>(
}

//--- an_unslotted_consumer_over_a_walk_of_an_owned_list_takes_its_borrows
// [rs-generic-proj] Read only over a walk of an owned list, the consumer's
// `T` is what the walk lends: a borrow.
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
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    println("${ureduce(uiter(squad), 0, (a, q) -> a + q.hp)}")
    //~ emits: crate::ureduce__It_A_Fn_::<crate::UIter<'_, crate::Player>, &crate::Player, i32, ()>(
}

//--- an_unslotted_list_of_places_over_positions_is_copied_flat
// [rs-generic-proj] An unslotted list form answering `Mut List<proj(list)
// T>` over a list of positions answers borrows of them, copied flat into
// the positions the caller holds.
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
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let kept = ufilter(hurt, (q) -> q.hp < 5)
    //~ emits: crate::ufilter__List_Fn_::<usize, ()>(
    //~ emits: .into_iter().copied().collect::<Vec<usize>>()
    for p in kept { p.hp = 100 }
}

//--- an_unslotted_element_taken_out_of_a_list_of_positions_is_a_handle
// [rs-generic-proj] A result that is one of the positions (`remove_first`'s
// `T?`) is the position, which the caller binds as a handle into the root
// (std's platform `remove_first` renders the same way over positions).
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
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    //~ emits: : usize = crate::uremove_first::<usize>(&mut hurt).expect(
    let r = uremove_first(hurt) ?: unreachable!()
    //~ emits: squad[__h
    println(r.name)
}

//--- an_unslotted_first_of_a_walk_of_positions_is_refused
// [rs-generic-proj] The same for the walk form of `first`, which answers
// the stepped position.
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
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let f = ufirst(uiter(hurt)) ?: unreachable!()
    //~ refused[rs-generic-proj:shape]
    //~ refused[rs-canbe-proj:unsupported]
    println(f.name)
}
