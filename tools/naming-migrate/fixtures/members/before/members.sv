// A struct holds its fields only.
export struct Point {
    x: Int
    y: Int

    // The sum of both coordinates.
    fn total(p: Point) -> Int {
        return p.x + p.y
    }

    fn scale(p: Point, by: Int) -> Point {
        return Point { x: p.x * by, y: p.y * by }
    }
}

struct Box<T> {
    item: T

    fn unbox<T>(b: Box<T>) -> T {
        return b.item
    }

    fn map<T, U>(b: Box<T>, f: (T) -> U) -> Box<U> {
        return Box { item: f(b.item) }
    }

    fn plain(n: Int) -> Int {
        return n
    }
}

struct Bag<T> canbe Mut {
    count: Int

    fn add<T>(bag: Mut Bag<T>, elem: T) -> None {
        bag.count = bag.count + 1
    }

    refn add(bag: Mut Bag<T>, elem: T) => bag: +NonEmpty
}

struct Unit {
    fn id(u: Unit) -> Unit => !u {
        return u
    }
}

// A union is arms and obligations.
export type Shape = Circle | Square {
    // The size of the shape.
    fn size(s: Shape) -> Int {
        return 1
    }
}

// A member on the declaration's own line stays.

type Tiny = Circle | Square { fn tiny(t: Tiny) -> Int { return 1 } }

struct Circle { r: Int }
struct Square { side: Int }

qualifier Positive for Int {
    fn qualifies(n: Int) -> Bool {
        return n > 0
    }

    fn half(n: Positive Int) -> Int {
        return n / 2
    }
}

qualifier Tidy for Str {
    fn qualifies(s: Str) -> Bool {
        return true
    }
}

fn main() {
}
