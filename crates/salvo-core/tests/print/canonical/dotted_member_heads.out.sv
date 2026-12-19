// [fn-dotted-head] [body-member] A function about a type is a top-level dotted head, a refinement a top-level `refn`, and a block defines its members inside it.
struct Json {
    text: Str
}

fn Json.to_str(json: Json) -> Str {
    return json.text
}

qualifier Positive for Int {
    fn qualifies(n: Int) -> Bool {
        return n > 0
    }
}

fn Positive.half(n: Positive Int) -> Int {
    return n / 2
}

struct Bag<T> canbe Mut {
    items: Mut List<T>
}

refn add<T>(bag: Mut Bag<T>, elem: T) => bag: +NonEmpty

namespace Shapes {
    struct Pool {
        n: Int
    }

    constructor fn Pool.new(n: Int) -> Shapes.Pool {
        return Shapes.Pool { n: n }
    }

    fn Pool.area(p: Shapes.Pool) -> Int {
        return p.n
    }
}
