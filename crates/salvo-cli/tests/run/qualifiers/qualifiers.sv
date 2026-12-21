// qualifiers
//
// Compile-and-run data ([test-run-data]), moved from the codegen tests.

//--- qualifiers

struct Person {
    name: Str,
    surname: Str? = None,
    age: Int
}

qualifier Surname for Person {
    surname: Str

    fn qualifies(person: Person) -> Bool {
        return person.surname is Str
    }
}

qualifier Positive for Int {
    fn qualifies(int: Int) -> Bool {
        return int > 0
    }
}

fn Person.full_name(person: Person) -> Str {
    return person.name
}

fn Surname.full_name(person: Surname Person) -> Str {
    return "${person.name} ${person.surname}"
}

fn describe(person: Person) [Console] {
    if person is Surname {
        println(full_name(person))
    } else {
        println(full_name(person))
    }
}

fn check(n: Int) [Console] {
    if n is Positive {
        println("${n} is positive")
    } else {
        println("${n} is not positive")
    }
}

fn main() [use] {
    use StdConsole
    describe(Person {name: "Roland", surname: "Elliott", age: 36})
    describe(Person {name: "Anon", age: 3})
    check(5)
    check(-2)

    let current: Int? = 3
    while current is Int c {
        println("tick ${c}")
        current = if c > 1 { c - 1 } else { None }
    }

    let inner: Result<Str, Int> = Ok("yes")
    let nested: Result<Result<Str, Int>, Bool> = Ok(inner)
    if nested is Ok nested_ok {
        let back: Result<Str, Int> = nested_ok
        if back is Ok back_ok {
            println("inner ok: ${back_ok}")
        }
    }
}
//= stdout
//= Roland Elliott
//= Anon
//= 5 is positive
//= -2 is not positive
//= tick 3
//= tick 2
//= tick 1
//= inner ok: yes

//--- an_index_claim_tested_over_an_array
// [col-slice] `i is Idx(xs)` over an array, a parameter (a borrowed run on
// Rust) and a local: the claim's own bound test, its measure the array's
// `size`.
fn probe(xs: Array<Int>, i: Int) [Console] -> None {
    if i is Idx(xs) {
        println("in ${xs[i]}")
    } else {
        println("out ${i}")
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs = array_by(3, (i) -> i * 10)
    probe(xs, 1)
    probe(xs, 3)
    probe(xs, -1)
    let j = 2
    if j is Idx(xs) { println("local ${xs[j]}") }
}
//= stdout
//= in 10
//= out 3
//= out -1
//= local 20
