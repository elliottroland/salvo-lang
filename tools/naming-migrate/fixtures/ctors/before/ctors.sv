fn Bag<T>(first: T) -> Bag<T> { return first }
fn Bag<T>() -> Bag<T> { return first }
fn Mut Pool<T>() -> Mut Pool<T> { return x }
fn Cart<T>(...items: Array<T>) -> Cart<T> { return items }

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
    // Mut List(1)
}
