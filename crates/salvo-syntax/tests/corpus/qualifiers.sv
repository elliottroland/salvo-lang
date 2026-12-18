qualifier Surname for Person

qualifier Old for Person

qualifier Ok<T> for T
qualifier Err<T> for T

qualifier Something<S, T> for Pair<S, T>
qualifier FirstStr<T> for Pair<Str, T>
qualifier Ints for Pair<Int, Int>

type Result<S, T> = Ok S | Err T

qualifier Positive for Int {
    fn qualifies(int: Int) -> Bool {
        return int > 0
    }
}

qualifier NonNegative for Int {
    fn qualifies(int: Int) -> Bool {
        return int >= 0
    }
}

qualifier HasSurname for Person {
    surname: Str

    fn qualifies(person: Person) -> Bool {
        return person.surname is Str
    }
}

qualifier RandomPositive for Int

// Constructor function: `-> Int as RandomPositive` marks it; return points
// return plain Int values which gain the qualifier by construction.
fn random_positive_int() [Random<Int>] -> +RandomPositive Int {
    let num = next_random()
    while num <= 0 {
        num = next_random()
    }
    return num
}

fn checks(person: Person) -> None {
    let p: Old Surname Person | None = check_old_surname(person)
    if p is Surname {
        println("has surname")
    } elif p is Person {
        println("plain person")
    } else {
        println("nothing")
    }
    let nested: Ok (Ok Str | Err Int) | Err Bool = some_function()
    let pair = (person, check_surname(person))
}

// [qual-retype] `x ::= -Q` drops a qualifier: after the arm test, the subject
// reads with the claim *removed*, which is what opens a qualified union.
fn describe(outcome: Ok (Ok Int | Err Str) | Err Str) [Console] -> None {
    when outcome {
        is Ok {
            outcome ::= -Ok
            when outcome {
                is Ok {
                    println("value ${outcome}")
                }
                is Err {
                    println("inner error ${outcome}")
                }
            }
        }
        is Err {
            println("outer error ${outcome}")
        }
    }
}

fn read_only(list: Mut List<Int>) [Console] -> None => list: Mut {
    list ::= -Mut
    println("size ${size(list)}")
}

// [qual-refn] A qualifier states what functions it does not own do to *its*
// claim. `add` mutates its list, so [deduce-syntax] forbids it from
// promising `NonEmpty` back — but appending can never empty a list, and the
// qualifier that owns the claim may say so.
qualifier NonEmpty<T> for List<T> {
    fn qualifies(list: List<T>) -> Bool {
        return size(list) > 0
    }

    // Adding an element makes the list non-empty.
    refn add(list: Mut List<T>, elem: T) => list: +NonEmpty

    // [qual-refn-scope] And removal can take it away again. Every refinement
    // lives in the qualifier whose claim it is about — there is no top-level
    // form.
    refn remove_first(list: Mut NonEmpty List<T>) => list: -NonEmpty
}
