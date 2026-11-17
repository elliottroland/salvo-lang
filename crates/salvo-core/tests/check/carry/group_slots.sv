// [struct-slot] [cmp-carry] [proj-root-slot] A struct's fn slots may be
// declared by a fns group, one slot per member, as a constructor's
// implicit group declares its members: `struct HashMap<K, V>(?Hashed<K>)`
// has the slots `hash` and `eq`, and a use names them by the members.
// Roots come first.

//--- a_group_declares_one_slot_per_member
struct HashMap<K, V>(?Hashed<K>) canbe Mut {
    keys: Mut List<K>,
    values: Mut List<V>
}

struct Lookup<K, V>(m, ?Hashed<K>) {
    map: proj(m) HashMap<K, V>
}

fn size_of<K, V>(map: HashMap<K, V>(?hash, ?eq)) -> Int {
    return size(map.keys)
}

fn same_key<K, V>(map: HashMap<K, V>(?hash, ?eq), a: K, b: K) -> Bool {
    return hash(a) == hash(b) && eq(a, b)
}

fn lookup<K, V>(m: HashMap<K, V>(?hash, ?eq)) -> Lookup<K, V>(m, ?hash, ?eq) {
    return Lookup { map: m }
}

//~ error[cmp-binder:unknown-slot]
fn wrong<K, V>(map: HashMap<K, V>(?cmp)) -> Int {
    return size(map.keys)
}

fn main() -> None {
    let m = Mut HashMap<Str, Int> { keys: Mut List<Str>(), values: Mut List<Int>() }
    let _n = size_of(m)
    let _s = same_key(m, "a", "b")
    let _l = lookup(m)
}

//--- an_unknown_group_declares_nothing
//~ error[cmp-carry:unknown-group]
struct Bag<K>(?Nope<K>) {
    k: K
}
