// [fn-dotted-head] [fn-attached] [qual-refn-scope] The functions about a type
// are top-level dotted heads, a refinement is a top-level `refn`, and a
// namespace block defines its members inside it.
//
// Compile-and-run data ([test-run-data]).

//--- a_struct_function_is_called_bare_by_dot_and_by_full_name

struct Person {
    name: Str,
    age: Int
}

fn Person.older(a: Person, b: Person) [] -> Bool {
    return a.age > b.age
}

fn Person.label(p: Person) [] -> Str {
    return "${p.name} (${p.age})"
}

fn main() [use] -> None {
    use StdConsole()
    let a = Person { name: "Ada", age: 36 }
    let b = Person { name: "Bo", age: 29 }
    println(label(a))
    println(b.label())
    println(Person.label(b))
    println("${older(a, b)} ${a.older(b)} ${Person.older(b, a)}")
}
//= stdout
//= Ada (36)
//= Bo (29)
//= Bo (29)
//= true true false

//--- a_union_has_a_top_level_function

struct Circle { r: Int }

struct Square { side: Int }

type Shape = Circle | Square

fn Shape.area(shape: Shape in ?root) [] -> Int {
    return when shape {
        is Circle { 3 * shape.r * shape.r }
        is Square { shape.side * shape.side }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shape = Circle { r: 2 }
    let b: Shape = Square { side: 3 }
    println("${Shape.area(a)} ${b.area()}")
}
//= stdout
//= 12 9

//--- a_qualifier_has_a_top_level_function

qualifier Positive for Int {
    fn qualifies(n: Int) -> Bool {
        return n > 0
    }
}

fn Positive.half(n: Positive Int) [] -> Int {
    return n / 2
}

fn main() [use] -> None {
    use StdConsole()
    let n = 9
    if n is Positive {
        println("${Positive.half(n)} ${n.half()}")
    }
}
//= stdout
//= 4 4

//--- a_type_in_a_namespace_block_has_its_constructor_in_the_block

namespace Shapes {
    struct Pool canbe Mut {
        n: Int
    }

    constructor fn Pool.new(n: Int) [] -> Shapes.Pool {
        return Shapes.Pool { n: n }
    }

    constructor fn Pool.Mut.new(n: Int) [] -> Mut Shapes.Pool {
        return Mut Shapes.Pool { n: n + 100 }
    }

    fn Pool.size(p: Shapes.Pool) [] -> Int {
        return p.n
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a = Shapes.Pool(3)
    let b = Mut Shapes.Pool(4)
    println("${a.size()} ${Shapes.Pool.size(b)}")
}
//= stdout
//= 3 104

//--- a_top_level_refinement_establishes_a_claim

struct Stack<T> canbe Mut {
    items: Mut List<T>
}

fn push<T>(s: Mut Stack<T>, value: T) [] -> None => s: Mut, !value {
    s.items.add(value)
}

refn push<T>(s: Mut Stack<T>, value: T) => s: +NonEmpty

fn top<T>(s: NonEmpty Stack<T>) [] -> Int => s {
    return s.items.size()
}

fn main() [use] -> None {
    use StdConsole()
    let s = Mut Stack<Int> { items: Mut List() }
    push(s, 1)
    push(s, 2)
    println("${top(s)}")
}
//= stdout
//= 2

//--- a_stamp_is_in_the_types_namespace
// [obligation-by] `: Ordered<self> by auto/` stamps `Point.cmp`, reached by its full name, bare, and by name as a value.

struct Point : Ordered<self> by auto/, Hashed<self> by auto/ {
    x: Int,
    y: Int
}

fn pick<T>(a: T, b: T, ?Ordered<T>) [] -> Int => a, b {
    return cmp(a, b)
}

fn main() [use] -> None {
    use StdConsole()
    let p = Point { x: 1, y: 2 }
    let q = Point { x: 1, y: 3 }
    println(Point.cmp(p, q))
    println(cmp(q, p))
    println(pick(p, q, cmp = Point.cmp))
    println(pick(p, q, cmp = cmp))
    println(Point.eq(p, p))
    println(eq(p, q))
}
//= stdout
//= -1
//= 1
//= -1
//= -1
//= true
//= false
