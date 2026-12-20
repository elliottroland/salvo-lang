// [place] [col-locate] [rs-path] [rs-loc] Containers written in Salvo hand
// out projections themselves: locators over an array field (an index step,
// a range step), a hash map's delegation and search, and names bound to an
// array's elements, written through on both backends.

//--- an_array_list_hands_out_positions
// [col-locate] [col-idx] The `ArrayList` of Projections.md: a total `get`
// on an `Idx(list)` index, an optional one, a slice sorted in place, two
// results proven `Disjoint`, a write through `get` on a kept parameter,
// and the locator as a `?Get` and as a fn-typed argument.
struct Player canbe Mut { name: Str, hp: Int }
struct Counter canbe Mut { n: Int }

struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn size<T>(list: ArrayList<T>) -> Int {
    return list.len
}

fn Idx.get<T>(list: ArrayList<T>, i: Idx(list) Int) -> T in list {
    return list.items[i]
}

fn ArrayList.get<T>(list: ArrayList<T>, i: Int) -> (T in list)? {
    if i is Idx(list) { return list.items[i] }
    return None
}

fn slice<T>(list: ArrayList<T>, from: Int, to: Int) -> Mut Array<T> in list {
    return list.items[from..to]
}

fn bump_at<C, L>(c: C, l: L, ?Get<C, L, Mut Counter>) -> None {
    let counter = get(c, l) ?: return
    counter.n = counter.n + 1
}

fn heal_first(list: ArrayList<Mut Player>) -> None {
    let p = get(list, 0) ?: unreachable!()
    p.hp = p.hp + 1000
}

fn bump_with(cs: ArrayList<Mut Counter>, i: Int, locate: (c: ArrayList<Mut Counter>, k: Int) -> (Mut Counter in c)?) -> None {
    let counter = locate(cs, i) ?: return
    counter.n = counter.n + 10
}

fn main() [use] {
    use StdConsole()
    let list: Mut ArrayList<Mut Player> = Mut ArrayList { items: array_of(Mut Player { name: "Ada", hp: 1 }, Mut Player { name: "Bo", hp: 2 }), len: 2 }
    let first = get(list, 0) ?: unreachable!()
    first.hp = 5
    println((get(list, 0) ?: unreachable!()).hp)
    for i in range(0, size(list)) {
        if i is Idx(list) {
            let p = get(list, i)
            p.hp = p.hp + 100
        }
    }
    println("${(get(list, 0) ?: unreachable!()).hp} ${(get(list, 1) ?: unreachable!()).hp}")
    println(get(list, 7) is None)
    heal_first(list)
    let a = get(list, 0) ?: unreachable!()
    let d = get(list, 1) ?: unreachable!()
    if d is Disjoint(a) {
        a.hp = a.hp + 10
        d.hp = d.hp + 10
    }
    println("${a.name} ${a.hp} ${d.name} ${d.hp}")
    let nums: Mut ArrayList<Int> = Mut ArrayList { items: array_of(5, 3, 9, 1, 7), len: 5 }
    let s = slice(nums, 1, 4)
    sort(s)
    println(nums.items)
    let cs: Mut ArrayList<Mut Counter> = Mut ArrayList { items: array_of(Mut Counter { n: 0 }), len: 1 }
    bump_at(cs, 0)
    bump_at(cs, 3)
    bump_with(cs, 0, get)
    println((get(cs, 0) ?: unreachable!()).n)
}
//= stdout
//= 5
//= 105 102
//= true
//= Ada 1115 Bo 112
//= [5, 1, 3, 9, 7]
//= 11

//--- a_hash_map_delegates_and_searches
// [rs-loc] The `HashMap` of Projections.md: `get` delegates to the
// bucket list's locator, searches the bucket (a container of the
// program's own, iterated through its `iter`) and answers a field of the
// element found; writing through the result changes the map.
// [struct-slot] Its fn slots are declared by the fns group `?Hashed<K>`,
// one per member, and named by the members at a use (`(?hash, ?eq)`); a
// view of the map names its root first, then the same slots.
struct Score canbe Mut { score: Int }

struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn size<T>(list: ArrayList<T>) -> Int {
    return list.len
}

fn ArrayList.get<T>(list: ArrayList<T>, i: Int) -> (T in list)? {
    if i is Idx(list) { return list.items[i] }
    return None
}

fn iter<T>(list: ArrayList<T>) -> Mut ArrayIter<T>(list) => list {
    return iter(list.items)
}

struct Entry<K, V> canbe Mut { key: K, value: V }

struct HashMap<K, V>(?Hashed<K>) canbe Mut {
    buckets: Mut ArrayList<Mut ArrayList<Mut Entry<K, V>>>
}

struct Lookup<K, V>(m, ?Hashed<K>) {
    map: HashMap<K, V> in m,
    key: K
}

fn lookup<K, V>(m: HashMap<K, V>(?hash, ?eq), key: K) -> Lookup<K, V>(m, ?hash, ?eq) => m, !key {
    return Lookup { map: m, key: key }
}

fn found<K, V>(l: Lookup<K, V>(?m, ?hash, ?eq)) -> Bool {
    return !(get(l.map, l.key) is None)
}

fn bucket_of<K, V>(map: HashMap<K, V>(?hash, ?eq), key: K) -> Int {
    let n = to_long(size(map.buckets))
    return to_int(((hash(key) % n) + n) % n)
}

fn HashMap.get<K, V>(map: HashMap<K, V>(?hash, ?eq), key: K) -> (V in map)? {
    let bucket = get(map.buckets, bucket_of(map, key)) ?: unreachable!()
    for e in bucket {
        if e.key == key { return e.value }
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let one = Mut ArrayList { items: array_of(Mut Entry { key: "a", value: Mut Score { score: 1 } }, Mut Entry { key: "b", value: Mut Score { score: 2 } }), len: 2 }
    let map: Mut HashMap<Str, Mut Score> = Mut HashMap<Str, Mut Score>(?hash, ?eq) { buckets: Mut ArrayList { items: array_of(one), len: 1 } }
    let s = get(map, "b") ?: unreachable!()
    s.score += 1
    println((get(map, "b") ?: unreachable!()).score)
    println((get(map, "a") ?: unreachable!()).score)
    println(get(map, "zz") is None)
    println(found(lookup(map, "a")))
    println(found(lookup(map, "q")))
}
//= stdout
//= 3
//= 1
//= true
//= true
//= false

//--- a_search_through_a_reversed_walk_finds_the_last_match
// [rs-loc] A container whose `iter` answers std's `reversed`: a locator's
// `for` steps that walk, back to front, so it finds the last entry with
// the key, and writing through it changes that one.
struct Entry canbe Mut { key: Str, n: Int }

struct Stack<T> canbe Mut {
    items: Mut List<T>
}

fn iter<T>(s: Stack<T>) -> Mut ListReversedIter<T>(s) => s {
    return reversed(s.items)
}

fn find(s: Stack<Mut Entry>, key: Str) -> (Mut Entry in s)? {
    for e in s {
        if e.key == key { return e }
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let s: Mut Stack<Mut Entry> = Mut Stack { items: Mut List(Mut Entry { key: "a", n: 1 }, Mut Entry { key: "b", n: 2 }, Mut Entry { key: "a", n: 3 }) }
    let e = find(s, "a") ?: unreachable!()
    e.n += 100
    for x in s.items {
        println("${x.key} ${x.n}")
    }
    println(find(s, "zz") is None)
}
//= stdout
//= a 1
//= b 2
//= a 103
//= true

//--- a_search_through_a_walk_of_ones_own
// [rs-loc] A walk struct of the program's own, of `ListIter`'s shape, whose
// `next` skips every other element: the locator's `for` sees only the
// places it hands out.
struct Entry canbe Mut { key: Str, n: Int }

struct Bag<T> canbe Mut {
    items: Mut List<T>
}

struct Skip<T>(l) : Next<self, T in l> canbe Mut {
    items: List<T> in l,
    at: Int
}

fn next<T>(p: Mut Skip<T>(?l)) -> (T in ?l)? => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return None
    }
    p.at = p.at + 2
    return elem
}

fn iter<T>(b: Bag<T>) -> Mut Skip<T>(b) => b {
    return Mut Skip<T> { items: b.items, at: 0 }
}

fn find(b: Bag<Mut Entry>, key: Str) -> (Mut Entry in b)? {
    for e in b {
        if e.key == key { return e }
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let b: Mut Bag<Mut Entry> = Mut Bag { items: Mut List(Mut Entry { key: "a", n: 1 }, Mut Entry { key: "b", n: 2 }, Mut Entry { key: "b", n: 3 }) }
    let e = find(b, "b") ?: unreachable!()
    e.n += 100
    for x in b.items {
        println("${x.key} ${x.n}")
    }
    println(find(b, "a") is None)
}
//= stdout
//= a 1
//= b 2
//= b 103
//= false

//--- a_search_through_reversed_finds_the_last_match
// [rs-loc] A locator's `for` over `reversed(xs)` steps std's reversed walk,
// so it answers the last element that matches.
struct P canbe Mut { name: Str, hp: Int }

fn last_hurt(xs: List<Mut P>) -> (Mut P in xs)? {
    for p in reversed(xs) {
        if p.hp < 5 { return p }
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List(Mut P { name: "a", hp: 1 }, Mut P { name: "b", hp: 9 }, Mut P { name: "c", hp: 2 })
    let p = last_hurt(xs) ?: unreachable!()
    p.hp = 50
    for x in xs { println("${x.name} ${x.hp}") }
}
//= stdout
//= a 1
//= b 9
//= c 50

//--- a_name_bound_to_an_array_element_is_its_place
// [place] [rs-elem-mut] `let h = a[i]` names the element, so writing
// through `h` (or a field path under it, or lending it as `Mut`) writes the
// array; a read-only binding reads.
struct Inner canbe Mut { v: Int }
struct P canbe Mut { hp: Int, inner: Mut Inner }

fn heal(p: Mut P) -> None {
    p.hp = p.hp + 100
}

fn main() [use] {
    use StdConsole()
    let a: Array<Mut P> = array_of(Mut P { hp: 1, inner: Mut Inner { v: 0 } }, Mut P { hp: 2, inner: Mut Inner { v: 0 } })
    let h = a[1]
    h.hp = 5
    println(a[1].hp)
    let g = a[0]
    g.inner.v = 7
    println(a[0].inner.v)
    let k = a[1]
    heal(k)
    let m = a[1].inner
    m.v = 9
    let w = k.inner
    w.v = w.v + 1
    println("${a[1].hp} ${a[1].inner.v}")
    let r: Array<P> = array_of(P { hp: 3, inner: Mut Inner { v: 1 } })
    let x = r[0]
    println(x.hp)
}
//= stdout
//= 5
//= 7
//= 105 10
//= 3

//--- a_local_holding_a_position_assigned_whole
// [rs-loc] `best` holds the position `get` answers, and `best = x`
// re-points it at the walk's element; on Rust the index moves. So does a
// writable one's.
struct P canbe Mut { n: Int }

fn largest<T>(list: List<T>, ?cmp: (a: T, b: T) -> Int) -> (T in list)? => list {
    let best = get(list, 0) ?: return None
    for x in list {
        if cmp(x, best) > 0 { best = x }
    }
    return best
}

fn strongest(ps: Mut List<Mut P>) -> (Mut P in ps)? => ps {
    let best = get(ps, 0) ?: return None
    for x in ps {
        if x.n > best.n { best = x }
    }
    return best
}

fn main() [use] -> None {
    use StdConsole()
    println(largest(List(3, 9, 1)) ?: 0)
    println(largest(List("b", "c", "a")) ?: "none")
    let ps = Mut List(Mut P { n: 1 }, Mut P { n: 5 }, Mut P { n: 3 })
    let s = strongest(ps) ?: unreachable!()
    s.n = s.n + 1
    for p in ps { println(p.n) }
}
//= stdout
//= 9
//= c
//= 1
//= 6
//= 3
