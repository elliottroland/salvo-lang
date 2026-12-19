// Constructor calls stay as written; only a user's own type-named heads change.

struct Bag canbe Mut {
    size: Int
}

struct Pool canbe Mut {
    size: Int
}

struct Cart {
    size: Int
}

struct Pair {
    size: Int
}

struct Rank {
    size: Int
}

provenance qualifier Good<T> for T

// A head whose only parameter is implicit takes no argument: `new_empty`.
fn Rank<T>(?Ordered<T>) -> Rank<T> { return x }

// A head with a parameter.
fn Bag<T>(first: T) -> Bag<T> { return first }

// A head with none.
fn Bag<T>() -> Bag<T> { return first }

fn Mut Pool<T>() -> Mut Pool<T> { return x }

export fn Mut Pool<T>(first: T) -> Mut Pool<T> { return x }

fn Cart<T>(...items: Array<T>) -> Cart<T> { return items }

fn Good<T>(value: T) [] -> +Good T => !value { return value }

// Two heads of one path that both become `new`: reported, not rewritten.
fn Pair<T>(a: T, b: T) -> Pair<T> { return a }
fn Pair<T>(a: T) -> Pair<T> { return a }

// A head of a type another module declares.
fn Mut List<T>(first: T, second: T) -> Mut List<T> => !first, !second { return x }
fn Mut List<T>(first: T) -> Mut List<T> => !first { return x }

// A flat `new` and `empty` of the user's own.
fn new(n: Int) -> Int { return n }
fn empty() -> Int { return 0 }

fn main() {
    let a = List(1, 2)
    let b = List()
    let c = List<Int>()
    let d = Mut List(1)
    let e = Mut List<Int>()
    let f = Mut Str("a", "b")
    let g = Map("a": 1)
    let h = Map()
    let i = Mut Map<Str, Int>()
    let j = Set(1, 2)
    let k = SortedSet(3)
    let l = SortedMap()
    let m = Mut SortedSet<Int>()
    let n = Bag(1)
    let o = Bag()
    let p = Mut Pool()
    let q = Ok(5)
    let cart = Cart()
    let cart2 = Cart(1, 2)
    let plain = Str("x")
    let r = "Mut List(1) and List(2)"
    let s = new(3) + empty()
    // Mut List(1)
}
