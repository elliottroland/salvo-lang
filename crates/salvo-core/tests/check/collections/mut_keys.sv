// [generic-canbe-mut] A keyed container's key parameter says `T !canbe Mut`:
// it never binds a type carrying `Mut`, a writable owned value or a writable
// place, because the container hashes or orders each key's value, which a
// write would change while it is a key. Read-only projections are keys; a
// write to their root ends the container that holds them.

//--- a_set_of_writable_places_is_refused
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[generic-canbe-mut:binds-mut]
    let _s = to_set(hurt)
}

//--- a_set_of_owned_mut_values_is_refused
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

fn main() -> None {
    //~ error[generic-canbe-mut:binds-mut]
    let s = Mut Set<Mut Player>()
    let _n = size(s)
}

//--- a_set_of_read_only_projections_is_a_key_until_its_root_changes
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

fn main() -> None {
    let squad = Mut List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let s = to_set(hurt)
    let _a = size(s)
    let _gone = remove_first(squad)
    //~ error[fate-poison:shared-root]
    let _b = size(s)
}

//--- a_generic_key_says_not_canbe_mut
// A type parameter passed to a `!canbe Mut` one must say it too, so the
// property holds through generic layers: refused at the definition, at its
// signature (which then speaks for its body) or at the call in its body.
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

//~ error[generic-canbe-mut:not-declared]
fn unmarked<T>(xs: List<proj(?root) T>, ?Hashed<T>) -> Set<proj(?root) T>(?hash, ?eq) => xs {
    return to_set(xs)
}

fn unmarked_body<T>(xs: List<proj(?root) T>, ?Hashed<T>) -> Int => xs {
    //~ error[generic-canbe-mut:not-declared]
    let s = to_set(xs)
    return size(s)
}

fn keyed<T !canbe Mut>(xs: List<proj(?root) T>, ?Hashed<T>) -> Set<proj(?root) T>(?hash, ?eq) => xs {
    return to_set(xs)
}

fn main() -> None {
    let owned = List(Player { name: "a", hp: 1 })
    let _ok = keyed(owned)
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[generic-canbe-mut:binds-mut]
    let _no = keyed(hurt)
}

//--- a_struct_holding_a_set_says_not_canbe_mut
struct Index<T> {
    //~ error[generic-canbe-mut:not-declared]
    seen: Set<T>
}

struct Marked<T !canbe Mut> {
    seen: Set<T>
}

struct Player canbe Mut { hp: Int }

//~ error[generic-canbe-mut:binds-mut]
fn bad(m: Marked<Mut Player>) -> None => m {}

//--- map_keys_are_checked_and_values_are_not
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let by_name = Mut Map<Str, Mut Player>()
    put(by_name, "a", Mut Player { name: "a", hp: 1 })
    let _n = size(by_name)
    //~ error[generic-canbe-mut:binds-mut]
    let by_player = Mut Map<Mut Player, Int>()
    let _m = size(by_player)
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[generic-canbe-mut:binds-mut]
    let _k = to_map(hurt, (p) -> (p, 1))
}

//--- not_canbe_takes_only_mut
//~ error[generic-canbe-mut:not-mut]
fn f<T !canbe Hashed>(x: T) -> None => x {}

//--- an_alias_a_qualifier_and_a_type_named_fn_say_it_too
// [generic-canbe-mut] A type alias's body, a qualifier's value slot and a
// type-named fn's result are written types like a signature's; a
// qualifier's member fns see its marks; an alias to a `Mut` type or a view
// struct with a place is refused where it is written.
struct Player canbe Mut { name: Str, hp: Int }

//~ error[generic-canbe-mut:not-declared]
type Keys<T> = Set<T>

type Marked<T !canbe Mut> = Set<T>

//~ error[generic-canbe-mut:not-declared]
qualifier InSet<T>(set: Set<T>) for T

qualifier Member<T !canbe Mut>(set: Set<T>) for T {
    fn qualifies(x: T, set: Set<T>(?hash, ?eq)) -> Bool {
        return contains(set, x)
    }
}

struct Bag<T !canbe Mut> { items: Set<T> }

//~ error[generic-canbe-mut:not-declared]
fn Bag<T>() -> Bag<T> {
    //~ warning[assert-fn:todo]
    return todo!()
}

type MP = Mut Player

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

//~ error[generic-canbe-mut:binds-mut]
fn by_alias(s: Set<MP>) -> Int => s {
    return size(s)
}

//--- one_missing_mark_is_one_diagnostic
// [generic-canbe-mut] A fn's signature refused for its `T` does not report
// the calls in its body again, and a struct with several keyed fields
// reports its `T` once.
//~ error[generic-canbe-mut:not-declared]
fn unmarked<T>(xs: List<proj(?root) T>, ?Hashed<T>) -> Set<proj(?root) T>(?hash, ?eq) => xs {
    let s = to_set(xs)
    return s
}

struct Twice<T> {
    //~ error[generic-canbe-mut:not-declared]
    a: Set<T>,
    b: Set<T>
}

//--- an_effect_member_says_it_and_an_effects_parameters_take_none
// [generic-canbe-mut] An effect member's own type parameter says
// `!canbe Mut`, and its calls are checked; an effect's or a handler's type
// parameters take no `!canbe`, as they take no `canbe`, so none is refused
// for want of it.
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

effect Registry<T> {
    fn all() -> Set<T>
    fn index<K !canbe Mut>(keys: List<K>, ?Hashed<K>) -> Set<K> => keys
    //~ error[generic-canbe-mut:not-declared]
    fn bad<K>(keys: List<K>) -> Set<K> => keys
}

handler MemRegistry for Registry<Player> {
    fn all() -> Set<Player> {
        return Set<Player>()
    }

    fn index<K !canbe Mut>(keys: List<K>, ?Hashed<K>) -> Set<K> {
        return to_set(keys)
    }

    //~ error[generic-canbe-mut:not-declared]
    fn bad<K>(keys: List<K>) -> Set<K> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

fn main() [use] -> None {
    use MemRegistry()
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[generic-canbe-mut:binds-mut]
    let _s = index(hurt)
}

handler AnyRegistry<T> for Registry<T> {
    fn all() -> Set<T> {
        //~ warning[assert-fn:todo]
        return todo!()
    }

    fn index<K !canbe Mut>(keys: List<K>, ?Hashed<K>) -> Set<K> {
        return to_set(keys)
    }

    //~ error[generic-canbe-mut:not-declared]
    fn bad<K>(keys: List<K>) -> Set<K> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

// Past the handler, a type parameter wants the mark again.
//~ error[generic-canbe-mut:not-declared]
fn after<T>(s: Set<T>) -> Int => s {
    return size(s)
}

//--- a_binding_not_from_the_container_is_still_one_key
// [generic-canbe-mut] A call that takes a keyed container is not checked
// again: `T` binds the set's own key, and another argument binding it to
// places does not fit.
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

fn fill<T !canbe Mut>(s: Mut Set<T>(?hash, ?eq), xs: List<T>) -> None => s: Mut, xs {}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let s = Mut Set<Player>()
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[call-resolve:no-overload]
    fill(s, hurt)
}
