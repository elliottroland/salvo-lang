// [union-decl] [union-set] An arm with no plain type name carries a written
// tag, and a set of such arms finds its union by the tags: `Items List<Int>`,
// a function arm `Call (() -> Int)`, and two arms of one constructor
// (`Ints List<Int>`, `Strs List<Str>`).

//--- a_tagged_list_arm
type Value = Int | Str | Items List<Int>

fn take(v: Int | Items List<Int>) -> Int {
    return 1
}

fn whole(v: Int | Str | Items List<Int>) -> Int {
    return 2
}

//--- two_arms_of_one_constructor
type Lists = Ints List<Int> | Strs List<Str>

fn which(l: Ints List<Int> | Strs List<Str>) -> Int {
    return when l {
        is Ints { 1 }
        is Strs { 2 }
    }
}

//--- a_function_arm
struct A {
    n: Int
}
struct C {
    n: Int
}
type Step = A | Call (() -> Int) | C

fn run(s: A | Call (() -> Int) | C) -> Int {
    return 1
}

fn some(s: A | C) -> Int {
    return 2
}
