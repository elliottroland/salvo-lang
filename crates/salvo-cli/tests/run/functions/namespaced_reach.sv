// [fn-reach] [ns-claim] A namespaced fn reached by its base name, by a dot
// call, by its full name as a value and through an effect's namespace runs the
// fn that was chosen, on every backend; `List.pick` and `Idx.pick` share an
// emitted spelling-free base name and stay two fns.
//
// Compile-and-run data ([test-run-data]).

//--- namespaced_fns_are_reached_by_base_name_dot_call_and_value
struct Person {
    age: Int
}

namespace Person {
    fn rank(a: Person, b: Person) -> Int {
        return a.age - b.age
    }
}

fn apply(f: (a: Person, b: Person) -> Int, a: Person, b: Person) -> Int {
    return f(a, b)
}

fn main() [use] -> None {
    use StdConsole()
    let a = Person { age: 5 }
    let b = Person { age: 2 }
    println(rank(a, b))
    println(a.rank(b))
    println(Person.rank(b, a))
    println(apply(Person.rank, a, b))
    println(apply(rank, b, a))
}
//= stdout
//= 3
//= 3
//= -3
//= 3
//= -3

//--- a_claim_pair_chooses_by_the_index_s_claim
namespace List {
    fn pick(xs: List<Int>, i: Int) -> Int? {
        if i < size(xs) {
            return 100 + i
        }
        return None
    }
}

namespace Idx {
    fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
        return 200 + i
    }
}

fn checked(xs: List<Int>, i: Int) -> Int? {
    return xs.pick(i)
}

fn precise(xs: List<Int>, i: Idx(xs) Int) -> Int {
    return xs.pick(i)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List(7, 8, 9)
    println(checked(xs, 1) ?: -1)
    println(checked(xs, 5) ?: -1)
    let i = 2
    if i is Idx(xs) {
        println(precise(xs, i))
        println(Idx.pick(xs, i))
    }
}
//= stdout
//= 101
//= -1
//= 202
//= 202
