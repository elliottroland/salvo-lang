// [fn-dotted-head] [ns-claim] [qual-refn-match] Functions declared by dotted
// heads in a claim's namespace and in a type's, a refinement aimed at one of
// them by its namespace, and a member imported by its full name run on every
// backend.
//
// Compile-and-run data ([test-run-data]).

//--- a_claim_pair_declared_by_dotted_heads_chooses_by_the_index_s_claim
fn List.pick(xs: List<Int>, i: Int) -> Int? {
    if i < size(xs) {
        return 100 + i
    }
    return None
}

fn Idx.pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
    return 200 + i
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
        println(List.pick(xs, i) ?: -1)
    }
}
//= stdout
//= 101
//= -1
//= 202
//= 202
//= 102

//--- a_type_and_a_claim_nest_in_either_order
fn List.Idx.at(xs: List<Int>, i: Idx(xs) Int) -> Int {
    return get(xs, i)
}

fn Idx.List.shift(xs: List<Int>, i: Idx(xs) Int) -> Int {
    return get(xs, i) + 100
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List(7, 8, 9)
    let i = 2
    if i is Idx(xs) {
        println(List.Idx.at(xs, i))
        println(Idx.List.shift(xs, i))
        println(Idx.at(xs, i))
        println(List.shift(xs, i))
    }
}
//= stdout
//= 9
//= 109
//= 9
//= 109

//--- a_refinement_aimed_at_one_namespace_holds_after_that_namespace_s_call
struct Sack {
    n: Int
}

export struct Bag canbe Mut {
    n: Int
}

fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n * 2
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    refn Bag.push(b: Mut Bag, n: Int) => b: +Full
}

fn take(b: Full Bag) -> Int {
    return b.n
}

fn main() [use] -> None {
    use StdConsole()
    let b = Mut Bag { n: 0 }
    Bag.push(b, 4)
    println(take(b))
    Sack.push(b, 4)
    println(b.n)
}
//= stdout
//= 4
//= 8

//--- a_member_is_imported_by_its_full_name
// FILE: shop.sv
export struct Person {
    n: Int
}

export fn Person.rank(a: Int, b: Int) -> Int {
    return a - b
}

export fn Person.other(a: Int) -> Int {
    return a * 10
}
// FILE: main.sv
import shop/Person.rank

fn main() [use] -> None {
    use StdConsole()
    println(Person.rank(5, 2))
    println(rank(9, 2))
}
//= stdout
//= 3
//= 7
