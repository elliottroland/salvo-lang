fn Bag.new<T>(first: T) -> Bag<T> { return first }
fn Bag.empty<T>() -> Bag<T> { return first }
fn Pool.mut<T>() -> Mut Pool<T> { return x }
fn Cart.new<T>(...items: Array<T>) -> Cart<T> { return items }

fn main() {
    let a = List.new(1, 2)
    let b = List.empty()
    let c = List.empty<Int>()
    let d = List.mut(1)
    let e = List.mut<Int>()
    let f = Str.mut("a", "b")
    let g = Map.new("a": 1)
    let h = Map.empty()
    let i = Map.mut<Str, Int>()
    let j = Set.new(1, 2)
    let k = SortedSet.new(3)
    let l = SortedMap.empty()
    let m = SortedSet.mut<Int>()
    let n = Bag.new(1)
    let o = Bag.empty()
    let p = Pool.mut()
    let q = Ok(5)
    let cart = Cart.new()
    let cart2 = Cart.new(1, 2)
    let plain = Str("x")
    let r = "Mut List(1) and List(2)"
    // Mut List(1)
}
