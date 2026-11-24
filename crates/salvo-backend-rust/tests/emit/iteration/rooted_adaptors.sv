// [rs-slot-root] Adaptors declaring their sources' roots: a struct whose fn
// fields are handed its declared roots takes one hidden root, `__R0_`, and
// its members are handed it per call. The rule is read off the struct's
// declaration, std's or the program's own.

//--- std_adaptors_take_their_handed_root
// std's `Filtering<It, T, [E]>(i, e)` and its `next`.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 })
    //~ emits(std/core/seq.rs): pub struct Filtering<It, T, E, __R0_> {
    //~ emits(std/core/seq.rs): pub fn next__Filtering_<It, T: Clone, E: Clone, __R0_>(e_: &E, t: &mut crate::std_core_seq::Filtering<It, T, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
    //~ emits: = crate::std_core_seq::next__Filtering_(&(), &mut __pass__3_, &squad);
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
}

//--- a_programs_own_adaptor_declaring_its_roots_takes_one_too
// [proj-struct-rooted-field] The same shape written by the program: its
// `T` is the elements' representation, `proj(e) T` spelled `T`.
struct Player canbe Mut { name: Str, hp: Int }

//~ emits: pub struct Picking<It, T, E, __R0_> {
//~|     pub src: It,
//~|     pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync>,
//~|     pub keep: std::sync::Arc<dyn Fn(&E, &T, &__R0_) -> bool + Send + Sync>,
//~| }
struct Picking<It canbe linear, T, [E]>(i, e) : Next<self, proj(e) T, [E]> canbe Mut {
    src: It(i)
    step: (s: Mut It(i)) [E] -> Emitted (proj(e) T) | Finished
    keep: (x: proj(e) T) [E] -> Bool
}

//~ emits: pub fn next<It, T: Clone, E: Clone, __R0_>(e_: &E, t: &mut crate::Picking<It, T, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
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
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 })
    for p in picking(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
}

//--- a_programs_own_rootless_adaptor_over_places_is_refused
// [rs-generic-proj] An adaptor declaring no roots keeps fn values over its
// `It`: over a walk of the caller's list it would keep a `'static` closure
// over a borrow (run data `iteration/rooted_adaptors.sv` runs it on
// Kotlin).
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
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 7 })
    //~ refused[rs-generic-proj:shape]
    for p in sifting(iter(squad), (q) -> q.hp < 5) {
        println(p.name)
    }
}

//--- the_identity_mapping_answers_positions_in_the_bundle
// [rs-slot-root] [proj-struct-rooted-field] `Mapping<It, T, U, [E]>(i, e,
// u)`'s `f` answers `proj(u) U`: at a call putting `u` in the elements'
// root, a lambda answering the element it is given (the identity mapping)
// answers the position it is handed, so the loop writes through the
// source's places.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 })
    //~ emits: move |__f0_, __x0_: &usize, __b_| *__x0_
    //~ emits: = crate::std_core_seq::next__Mapping_(&(), &mut __pass__3_, &squad);
    for p in mapping(iter(squad), (q) -> q) {
        p.hp = 10
    }
}

//--- a_mapping_answering_another_place_in_the_root_is_refused
// [rs-slot-root] A lambda answering a place in the elements' root other
// than its plain parameter has no position the backend can name.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    //~ refused[rs-iter-place:call]
    for p in mapping(iter(squad), (q) -> if q.hp > 3 { q } else { q }) {
        p.hp = 0
    }
}

//--- a_joined_element_answered_by_a_programs_fn_is_refused
// [rs-generic-proj] [proj-type-var] `either(hurt, b)` joins `squad` and
// `bench` (`T := proj(squad | bench) Mut Player`); its body answers a
// projection of a parameter it does not anchor, and a list of positions is
// given to it.
struct Player canbe Mut { name: Str, hp: Int }

//~ refused[rs-loc:returns-non-anchor-handle]
fn either<T>(list: List<T>, d: T) -> proj(d) T => list, d {
    return d
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let bench = Mut List(Mut Player { name: "z", hp: 9 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let b = get(bench, 0) ?: return
    //~ refused[rs-pos-list:unsupported]
    let e = either(hurt, b)
    println(e.name)
}

//--- a_mapping_answering_places_of_another_list_is_refused
// [rs-root-bundle] A mapping whose answers are in another root than its
// elements would need two hidden roots; refused rather than left to rustc.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let bench = List(Player { name: "z", hp: 9 })
    let b0 = get(bench, 0) ?: return
    //~ refused[rs-root-bundle:unsupported]
    for p in mapping(iter(squad), (q) -> b0) {
        println(p.name)
    }
}
