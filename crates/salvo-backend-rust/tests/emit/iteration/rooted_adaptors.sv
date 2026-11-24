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

//--- a_rootless_adaptor_over_places_is_refused
// [rs-generic-proj] An adaptor declaring no roots keeps fn values over an
// iterator holding the caller's places: the call would capture them, so it
// is refused rather than rendered (the checker's refusal of a write through
// it is WP-Q's).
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
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 })
    //~ refused[rs-generic-proj:kept-callback]
    for p in sifting(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
}

//--- the_identity_mapping_writing_its_places_is_refused
// [rs-generic-proj] `mapping(iter(squad), (q) -> q)` binds `U` to the
// source's places, and `Mapping` keeps `f` answering a `U`: refused (Kotlin
// runs it, run data `iteration/rooted_adaptors.sv`).
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List<Mut Player>(Mut Player { name: "a", hp: 3 })
    //~ refused[rs-generic-proj:kept-callback]
    for p in mapping(iter(squad), (q) -> q) {
        p.hp = p.hp + 1
    }
}
