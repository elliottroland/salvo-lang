// [col-map-iter] [col-map-entries] Walking a map: a `for` over a `Map` or a
// `SortedMap` binds a `MapEntry`, its key and value borrowed from the map;
// `keys()` binds an owned key from a copy of the keys, so a loop over it may
// change the map. Removing through the map while its entries are walked is
// refused: the key is a projection into the map `remove` takes mutably
// [proj-independent]. (A `put` inside an entry walk is not refused yet:
// ROADMAP §0bv.)

fn the_elements_of_a_map_walk(m: Map<Str, Int>, s: SortedMap<Int, Str>) [] -> Int => m, s {
    let n = 0
    for e in m {
        //~ type[MapEntry<Str, Int>(m)]
        type?(e)
        n = n + e.value
    }
    for { key, value } in s {
        //~ type[proj Int]
        type?(key)
        //~ type[proj(s) Str]
        type?(value)
        n = n + key + size(value)
    }
    for k in m.keys() {
        //~ type[Str]
        type?(k)
        n = n + size(k)
    }
    for k in s.keys() {
        n = n + k
    }
    return n
}

fn a_key_walk_may_change_the_map(m: Mut Map<Str, Int>, s: Mut SortedMap<Str, Int>) [] -> None => m: Mut, s: Mut {
    for k in m.keys() {
        let _gone = remove(m, k)
    }
    for k in s.keys() {
        let _gone = remove(s, k)
    }
}

fn an_entry_walk_holds_the_map(m: Mut Map<Str, Int>, s: Mut SortedMap<Str, Int>) [] -> None => m: Mut, s: Mut {
    for { key } in m {
        //~ error[proj-independent:shared]
        let _gone = remove(m, key)
    }
    for { key } in s {
        //~ error[proj-independent:shared]
        let _gone = remove(s, key)
    }
}
