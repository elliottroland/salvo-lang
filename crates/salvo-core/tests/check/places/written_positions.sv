// A written list of writable projections is a list of positions wherever
// it is written: a local's annotation, a lambda parameter's and a struct
// field's are the type `filter` answers over a `Mut List<Mut Player>`, as a
// declared parameter's is, and so is one in a fn type's parameter
// [proj-type-arg] [proj-type-arg-param].

//--- written_lists_of_places_are_what_filter_answers
// [proj-type-arg] None of these reports a mismatch between two types that
// print alike.
struct Player canbe Mut { name: Str, hp: Int }

struct Hold(e) {
    items: Mut List<Mut Player in e>
}

fn count(squad: List<Mut Player>, hurt: Mut List<Mut Player in squad>) -> Int {
    return size(hurt)
}

fn apply(squad: List<Mut Player>, hurt: Mut List<Mut Player in squad>, f: (h: Mut List<Mut Player in squad>) -> Int) -> Int {
    return f(hurt)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 })
    let h2: Mut List<Mut Player in squad> = filter(squad, (p) -> p.hp < 50)
    println(size(h2))
    let hurt: List<Mut Player in squad> = filter(squad, (p) -> p.hp < 50)
    println(size(hurt))
    let hold = Hold(squad) { items: filter(squad, (p) -> p.hp < 50) }
    println(size(hold.items))
    let more = filter(squad, (p) -> p.hp < 50)
    let heal = (h: Mut List<Mut Player in squad>) -> size(h)
    println(heal(more))
    println(count(squad, more))
    let g: (h: Mut List<Mut Player in squad>) -> Int = (h: Mut List<Mut Player in squad>) -> size(h)
    println(g(more))
    println(apply(squad, more, (h: Mut List<Mut Player in squad>) -> size(h)))
}
