struct Person canbe Mut {
    name: Str,
    surname: Str? = None,
    age: Int
}

struct Pair<S, T> {
    first: S,
    second: T
}

fn build() -> Person {
    let person: Person = Person {name: "Roland", age: 36}
    let person2 = Person {...person, surname: "Elliott", age: 25}
    let mutable_person = Mut Person {...person}
    let person3: Person = {name: "Roland", age: 36}
    let {name, age: their_age} = person
    let {address: {street, number: (n, _)}, age: _} = person
    let (a, b, c) = ("String", -1, true)
    let pair = (1, ("two", 3))
    let one = pair.0
    let two = pair.1.0
    let surname: Str? = person.surname
    return person2
}

fn mutate(person: Mut Person) {
    person.name = "Someone else"
    let age = ref person.age
    let {proj name, ref surname: last} = person
    age++
}

fn interpolate(person: Person) -> Str {
    return "Surname is ${person.surname ?: unreachable!()}"
}

struct Circle {
    radius: Int

    fn area(circle: Circle) -> Int {
        return 3 * circle.radius * circle.radius
    }
}

struct Square {
    side: Int
}

type Shape = Circle | Square : ToStr<self> {
    fn to_str(shape: Shape) -> Str {
        return when shape {
            is Circle { "circle" }
            is Square { "square" }
        }
    }

    fn area(shape: Shape) -> Int by measure

    refn grow(shape: Mut Shape) => shape: +Grown
}

// [assign-tuple] A tuple of places is an assignment target, in the long form
// and in the short form `p.(a, b)`, which the parser keeps as written.
struct Span canbe Mut {
    start: Int
    end: Int
}

fn flip(s: Mut Span, xs: Int[]) => s: Mut {
    (s.start, s.end) = (s.end, s.start)
    s.(start, end) = (0, 1)
    ((s.start, _), xs[0]) = ((2, 3), 4)
}
