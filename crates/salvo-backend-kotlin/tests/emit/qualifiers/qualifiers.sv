// Qualifiers: predicate qualifiers as `qualifies` functions, the mangled
// names of qualifier overloads, field overrides, and constructor functions.

//--- qualifiers_lower_to_predicates_and_mangled_overloads
// [is-qualifies] [fn-emit-name] [qual-field-override]
// The M4 demo (`QUALIFIERS_DEMO` in codegen_tests.rs): predicate qualifiers
// (`qualifies` calls at runtime), struct-field overrides with casts,
// qualifier-based overloading (with erasure mangling), `while x is T`, and
// qualified union groups.
struct Person {
    name: Str,
    surname: Str? = None,
    age: Int
}

// Predicate qualifiers become top-level `qualifies` functions.
//~ emits: fun Surname_qualifies_(person: Person): Boolean
qualifier Surname for Person {
    surname: Str

    fn qualifies(person: Person) -> Bool {
        return person.surname is Str
    }
}

//~ emits: fun Positive_qualifies_(int: Int): Boolean
qualifier Positive for Int {
    fn qualifies(int: Int) -> Bool {
        return int > 0
    }
}

fn Person.full_name(person: Person) -> Str {
    return person.name
}

// The qualified overload is mangled; the checker routes the narrowed call to
// it and the unqualified call to the base name.
//~ emits: fun Surname_full_name(person: Person): String
fn Surname.full_name(person: Surname Person) -> Str {
    // Field overrides read through a narrowing binding justified by the
    // claim [qual-field-override].
    //~ emits: : String = person.surname!!
    return "${person.name} ${person.surname}"
}

fn describe(person: Person) [Console] {
    // `is` predicate checks call them.
    //~ emits: if (salvo.main.Surname_qualifies_(person))
    if person is Surname {
        //~ emits: Str_println(console_, salvo.main.Surname_full_name(person))
        println(full_name(person))
    } else {
        //~ emits: Str_println(console_, salvo.main.Person_full_name(person))
        println(full_name(person))
    }
}

fn check(n: Int) [Console] {
    //~ emits: if (salvo.main.Positive_qualifies_(n))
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
    // `while x is T` lowers to a test-inside loop with a per-iteration
    // binding.
    //~ emits: if (!((current != null))) {
    //~ emits: val c: Int = current!!
    while current is Int c {
        println("tick ${c}")
        current = if c > 1 { c - 1 } else { None }
    }

    let inner: Result<Str, Int> = Ok("yes")
    let nested: Result<Result<Str, Int>, Bool> = Ok(inner)
    if nested is Ok {
        // A qualified union group is physically the inner union.
        //~ emits: val back: salvo.std.core.result.Result<String, Int> = nested_
        let back: Result<Str, Int> = nested
        if back is Ok inner_ok {
            println("inner ok: ${inner_ok}")
        }
    }
}

//--- predicate_qualifiers_may_have_constructors
// [qual-ctor-predicate] Predicate qualifiers may have constructor
// functions (same-file rule still applies): the constructor asserts the
// predicate by construction, qualifiers erase, and overloads on the
// qualified type resolve statically.
export qualifier Positive for Int {
    fn qualifies(int: Int) -> Bool {
        return int > 0
    }
}

// The constructor is a plain fn after erasure; the call site resolves to the
// Positive function (its namespaced name).
//~ emits: fun make(): Int
export fn make() -> +Positive Int {
    return 1
}

export fn Positive.describe(x: Positive Int) -> Str {
    return "positive"
}

export fn Int.describe(x: Int) -> Str {
    return "unknown"
}

export fn main() [use] -> None {
    use StdConsole
    //~ emits: salvo.main.Positive_describe(salvo.main.make())
    println(describe(make()))
}

//--- widening_materializes_the_peel_kotlin
// Kotlin materializes the same peel with a `val`.
// [throw-try] `is Ok` on a `try` outcome narrows to its `Ok` arm, and a binding
// at the payload's type reads the `Result` the body returned, so a branch can
// `when` the union inside the outcome; the members of a free-union row are
// `when` heads beside `Ok`.
// (`WIDEN_DEMO` in codegen_tests.rs.)
import std/throw/

fn wrapped(n: Int) [Throw<Str>] -> Result<Int, Str> {
    if n < 0 {
        throw("negative")
    }
    if n == 0 {
        return Err("zero")
    }
    return Ok(n)
}

struct Over {
    n: Int
}

struct Bad {
    why: Str
}

fn limit(n: Int) [Throw<Over>] -> Int {
    if n > 4 {
        throw(Over { n: n })
    }
    return n
}

fn vet(n: Int) [Throw<Bad>] -> Int {
    if n < 0 {
        throw(Bad { why: "negative" })
    }
    return n
}

fn describe(n: Int) [Console] -> None {
    let nested = try { wrapped(n) }
    when nested {
        //~ emits: : salvo.std.core.result.Result<Int, String> = ((nested as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.core.result.Result<Int, String>)
        is Ok nested_ok {
            let inner: Result<Int, Str> = nested_ok
            when inner {
                is Ok inner_ok {
                    println("value ${inner_ok}")
                }
                is Err inner_err {
                    println("error ${inner_err}")
                }
            }
        }
        is Err nested_err {
            println("thrown ${nested_err}")
        }
    }
}

fn main() [use] -> None {
    use StdConsole
    describe(7)
    describe(0)
    describe(-1)
    let mixed = try {
        let a = vet(1)
        limit(9)
    }
    when mixed {
        is Ok mixed_ok {
            println("mixed ok ${mixed_ok}")
        }
        is Bad {
            println("message text ${mixed.why}")
        }
        is Over {
            println("message number ${mixed.n}")
        }
    }
}
