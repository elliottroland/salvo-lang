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
fn unmarked<T>(xs: List<T in ?root>, ?Hashed<T>) -> Set<T in ?root>(?hash, ?eq) => xs {
    return to_set(xs)
}

fn unmarked_body<T>(xs: List<T in ?root>, ?Hashed<T>) -> Int => xs {
    //~ error[generic-canbe-mut:not-declared]
    let s = to_set(xs)
    return size(s)
}

fn keyed<T !canbe Mut>(xs: List<T in ?root>, ?Hashed<T>) -> Set<T in ?root>(?hash, ?eq) => xs {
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
    let _k = to_map_by(hurt, (p) -> (p, 1))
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
constructor fn Bag.new_empty<T>() -> Bag<T> {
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
fn unmarked<T>(xs: List<T in ?root>, ?Hashed<T>) -> Set<T in ?root>(?hash, ?eq) => xs {
    let s = to_set(xs)
    return s
}

struct Twice<T> {
    //~ error[generic-canbe-mut:not-declared]
    a: Set<T>,
    b: Set<T>
}

//--- an_effect_member_says_it
// [generic-canbe-mut] An effect member's own type parameter says
// `!canbe Mut`, and its calls are checked, in the effect and in a handler.
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

effect Registry<T !canbe Mut> {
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

handler AnyRegistry<T !canbe Mut> for Registry<T> {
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

//--- an_effects_unmarked_parameter_keys_nothing
// [generic-canbe-mut] An effect's type parameter keys a container in a
// member only if the effect says `!canbe Mut`, as a qualifier's does: once
// per parameter, however many members key by it.
struct Player { name: Str }

effect Registry<T> {
    //~ error[generic-canbe-mut:not-declared]
    fn all() -> Set<T>
    fn some() -> Set<T>
    fn first() -> T?
}

effect Marked<T !canbe Mut> {
    fn all() -> Set<T>
    fn by_name() -> Map<T, Str>
}

fn keyed<K !canbe Mut>(x: K) -> Int => x {
    return 0
}

// A prerequisite names the effect at a type too.
effect Needs<T> [
    //~ error[generic-canbe-mut:not-declared]
    Marked<T>
] {
    fn go() -> None
}

// A handler's own: its members, constructor parameters and state, whose
// initializers are not refused again.
//~ error[generic-canbe-mut:not-declared]
handler Loose<T>(items: Set<T>, first: T) for Marked<Int> {
    state {
        //~ warning[assert-fn:todo]
        seen: Set<T> = todo!()
        n: Int = keyed(first)
    }

    fn all() -> Set<Int> {
        //~ warning[assert-fn:todo]
        return todo!()
    }

    fn by_name() -> Map<Int, Str> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

// An initializer is checked with the handler's marks.
handler Plain<T>(first: T) for Marked<Int> {
    state {
        //~ error[generic-canbe-mut:not-declared]
        n: Int = keyed(first)
    }

    fn all() -> Set<Int> {
        //~ warning[assert-fn:todo]
        return todo!()
    }

    fn by_name() -> Map<Int, Str> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

handler Kept<T !canbe Mut>(first: T) for Marked<Int> {
    state {
        n: Int = keyed(first)
    }

    fn all() -> Set<Int> {
        //~ warning[assert-fn:todo]
        return todo!()
    }

    fn by_name() -> Map<Int, Str> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

//--- an_effects_marked_parameter_binds_no_mut
// [generic-canbe-mut] Where an effect's or a handler's `!canbe Mut`
// parameter is bound — a handler's face, an effect list, a handler's
// construction — it binds no type carrying `Mut`, and a type parameter
// passed there says the mark too. An owned read-only type is a key.
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

effect Registry<T !canbe Mut> {
    fn add(x: T) -> None => !x
    fn all() -> Set<T>
}

handler SetRegistry<T !canbe Mut>(items: Set<T>) for Registry<T> {
    state {
        seen: Set<T> = copy(items)
    }

    fn add(x: T) -> None {}

    fn all() -> Set<T> {
        return copy(items)
    }
}

handler Empty<T !canbe Mut> for Registry<T> {
    fn add(x: T) -> None {}

    fn all() -> Set<T> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

//~ error[generic-canbe-mut:not-declared]
handler Loose<T> for Registry<T> {
    fn add(x: T) -> None {}

    fn all() -> Set<T> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

//~ error[generic-canbe-mut:binds-mut]
handler Writable for Registry<Mut Player> {
    fn add(x: Mut Player) -> None {}

    //~ error[generic-canbe-mut:binds-mut]
    fn all() -> Set<Mut Player> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

fn keep(p: Player) [Registry<Player>] -> Int => !p {
    add(p)
    return size(all())
}

//~ error[generic-canbe-mut:binds-mut]
fn keep_mut() [Registry<Mut Player>] -> None {}

//~ error[generic-canbe-mut:not-declared]
fn keep_any<T>() [Registry<T>] -> None {}

// A handle's type, a fn type's effect row, an alias and a handler's
// dependencies name the effect at a type as well.
//~ error[generic-canbe-mut:binds-mut]
fn hand(_h: eff[Registry<Mut Player>]) -> None {}

//~ error[generic-canbe-mut:binds-mut]
fn run(_g: () [Registry<Mut Player>] -> None) -> None {}

//~ error[generic-canbe-mut:binds-mut]
effects Writes = [Registry<Mut Player>]

//~ error[generic-canbe-mut:binds-mut]
handler Leaning() [Registry<Mut Player>] for Registry<Player> {
    fn add(x: Player) -> None {}

    fn all() -> Set<Player> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

fn keep_marked<T !canbe Mut>() [Registry<T>] -> Int {
    return size(all())
}

fn wrap<T !canbe Mut>(x: T, ?Hashed<T>) [use] -> Int => !x {
    use SetRegistry(Set<T>())
    add(x)
    return keep_marked<T>()
}

fn wrap_any<T>() [use] -> None {
    //~ error[generic-canbe-mut:not-declared]
    use Empty<T>()
}

fn main() [use] -> None {
    use SetRegistry(Set<Player>())
    let _n = keep(Player { name: "a", hp: 1 })
}

fn main_mut() [use] -> None {
    //~ error[generic-canbe-mut:binds-mut]
    use Empty<Mut Player>()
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

//--- a_spawned_handler_checks_its_marks
// [generic-canbe-mut] A `spawn` constructs the handler as a `use` does.
struct Player canbe Mut { name: Str, hp: Int }

actor effect Pool<T !canbe Mut> {
    send fn size(out: Reply<Int>) => !out
}

handler Pooled<T !canbe Mut>() for Pool<T> {
    mailbox { capacity: 4 }

    send fn size(out: Reply<Int>) {
        out.send(0)
    }
}

fn main() [spawn] -> None {
    let p = pool(1)
    let _a = spawn Pooled<Player>() on p
    //~ error[generic-canbe-mut:binds-mut]
    let _b = spawn Pooled<Mut Player>() on p
}

//--- a_container_the_call_may_leave_out_binds_nothing
// [generic-canbe-mut] A call is not checked again only where it must be
// given a container over the variable: a defaulted or nullable parameter,
// or one holding containers in a list, may bind it with no container.
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

effect Registry<T !canbe Mut> {
    fn all() -> Set<T>
}

handler Defaulted<T !canbe Mut>(items: List<T> = List<T>(), seed: Set<T>? = None) for Registry<T> {
    fn all() -> Set<T> {
        //~ warning[assert-fn:todo]
        return todo!()
    }
}

fn sizes<T !canbe Mut>(sets: List<Set<T>>) -> Int => sets {
    return size(sets)
}

fn maybe<T !canbe Mut>(s: Set<T>?) -> Int => s {
    return 0
}

fn main() [use] -> None {
    //~ error[generic-canbe-mut:binds-mut]
    use Defaulted<Mut Player>()
    //~ error[generic-canbe-mut:binds-mut]
    let _a = sizes(List<Set<Mut Player>>())
    //~ error[generic-canbe-mut:binds-mut]
    let _b = maybe<Mut Player>(None)
    let s = Set<Player>()
    let _c = maybe(s)
}

//--- a_key_holds_no_mut_anywhere
// [generic-canbe-mut] `Mut` anywhere in a key's type is refused, type
// arguments included: a read-only `List<Mut Person>` still hands out
// writable elements, and a write through one would change the key's hash.
// `List<Person>` is a key.
struct Person canbe Mut { name: Str }

fn hash(p: Person) [] -> Long {
    return hash(p.name)
}

fn eq(a: Person, b: Person) [] -> Bool {
    return a.name == b.name
}

fn keyed<T !canbe Mut>(xs: List<T>, ?Hashed<T>) -> Set<T> => xs {
    return to_set(xs)
}

fn main() -> None {
    //~ error[generic-canbe-mut:binds-mut]
    let s = Mut Set<List<Mut Person>>()
    add(s, List(Mut Person { name: "a" }))
    for k in s {
        let p = get(k, 0) ?: unreachable!()
        p.name = "z"
    }
    let ok = Mut Set<List<Person>>()
    add(ok, List(Person { name: "a" }))
    let by = Mut Map<List<Person>, Int>()
    put(by, List(Person { name: "a" }), 1)
    //~ error[generic-canbe-mut:binds-mut]
    let _m = Mut Map<(Int, Mut Person), Int>()
    //~ error[generic-canbe-mut:binds-mut]
    let _o = Mut Set<List<Mut Person>?>()
    let _vals = Mut Map<Str, List<Mut Person>>()
    let lists = List(List(Mut Person { name: "a" }))
    //~ error[generic-canbe-mut:binds-mut]
    let _k = keyed(lists)
    let _fine = keyed(List(List(Person { name: "a" })))
}

//~ error[generic-canbe-mut:binds-mut]
fn written(s: Set<List<Mut Person>>) -> Int => s {
    return size(s)
}

//--- a_type_parameter_inside_a_key_says_not_canbe_mut
// [generic-canbe-mut] A type parameter of the caller anywhere in a key's
// type may be bound to a type carrying `Mut`, so it says `!canbe Mut` too.
struct Person { name: Str }

//~ error[generic-canbe-mut:not-declared]
fn lists<T>(s: Set<List<T>>) -> Int => s {
    return size(s)
}

fn marked<T !canbe Mut>(s: Set<List<T>>) -> Int => s {
    return size(s)
}

fn pairs<T>(xs: List<T>, ?Hashed<T>) -> Int => xs {
    //~ error[generic-canbe-mut:not-declared]
    let s = Mut Set<(Int, T)>()
    return size(s) + size(xs)
}

//--- a_struct_declaring_a_mut_field_is_no_key
// [generic-canbe-mut] A field written `Mut X` is writable in every value of
// its struct, a read-only one too, so a struct declaring one (at any depth
// of its fields) is no key. A `canbe Mut` field follows the struct's own
// `Mut`, so a plain value of the struct is a key.
struct Player canbe Mut { hp: Int }

struct Team { captain: Mut Player }

struct League { top: Team }

struct Roster { players: List<Mut Player> }

struct Squad canbe Mut { players: List<Player> canbe Mut }

struct Box<T> { v: T }

//~ error[generic-canbe-mut:binds-mut]
fn teams(s: Set<Team>) -> Int => s { return size(s) }

//~ error[generic-canbe-mut:binds-mut]
fn leagues(s: Set<League>) -> Int => s { return size(s) }

//~ error[generic-canbe-mut:binds-mut]
fn rosters(m: Map<Roster, Int>) -> Int => m { return size(m) }

//~ error[generic-canbe-mut:binds-mut]
fn boxes(s: Set<Box<Mut Player>>) -> Int => s { return size(s) }

fn squads(s: Set<Squad>) -> Int => s { return size(s) }

fn plain_boxes(s: Set<Box<Player>>) -> Int => s { return size(s) }

fn Team.hash(t: Team) [] -> Long {
    return hash(t.captain.hp)
}

fn Team.eq(a: Team, b: Team) [] -> Bool {
    return a.captain.hp == b.captain.hp
}

fn League.hash(l: League) [] -> Long { return 1 }
fn League.eq(a: League, b: League) [] -> Bool { return true }
fn Roster.hash(r: Roster) [] -> Long { return 1 }
fn Roster.eq(a: Roster, b: Roster) [] -> Bool { return true }
fn Squad.hash(s: Squad) [] -> Long { return 1 }
fn Squad.eq(a: Squad, b: Squad) [] -> Bool { return true }
fn Box.hash<T>(b: Box<T>) [] -> Long => b { return 1 }
fn Box.eq<T>(a: Box<T>, b: Box<T>) [] -> Bool => a, b { return true }

// The program that would corrupt the set: the write through the key's
// field is accepted, so the set is refused where it is made.
fn main() -> None {
    //~ error[generic-canbe-mut:binds-mut]
    let s = Mut Set<Team>()
    add(s, Team { captain: Mut Player { hp: 1 } })
    let _n = size(s)
}
