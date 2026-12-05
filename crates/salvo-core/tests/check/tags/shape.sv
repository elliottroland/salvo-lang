// [tag-transparent] A reader of a value's shape sees through its tags: a
// field read, a dot call and a `for` over a tagged value are the payload's.

//--- a_field_of_a_tagged_value
tag Good<T>
tag Bad<T>

struct P {
    name: Str,
    n: Int
}

fn field(g: Good P) [] -> Str { return g.name }
fn nested(g: Good (Bad P)) [] -> Int { return g.n }

fn applied() [] -> Str {
    let g = Good(P { name: "a", n: 1 })
    return g.name
}

//--- a_tagged_value_without_the_field
tag Good<T>

struct P {
    name: Str
}

fn missing(g: Good P) [] -> Int {
    //~ error[struct-field-resolve:no-field]
    return g.nope
}

fn not_a_struct(g: Good Int) [] -> Int {
    //~ error[struct-field-resolve:not-a-struct]
    return g.name
}

//--- a_dot_call_on_a_tagged_value
tag Good<T>

struct P {
    name: Str
}

struct Counter {
    step: (Int) -> Int
}

fn label(p: P) [] -> Str { return p.name }

fn uniform(g: Good P) [] -> Str { return g.label() }

fn through_a_field(g: Good Counter) [] -> Int { return g.step(1) }

//--- a_for_over_a_tagged_value
tag Good<T>

fn each(g: Good List<Int>) [] -> Int {
    let total = 0
    for x in g {
        total = total + x
    }
    return total
}
