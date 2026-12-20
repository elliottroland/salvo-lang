// [fn-type-named] Rule (c): a type-named fn must return the named base with
// at least the named qualifiers. `fn Mut List<T> -> Mut List<T>` is fine;
// returning a plain `List<T>` (missing `Mut`) is refused. Each a program of
// its own: they declare `List`'s constructors beside std's, over two
// elements so as not to collide with std's one-element shape.
//
// Correct: returns exactly the named type.
fn Mut List<T>(first: T, second: T) -> Mut List<T> => !first, !second {
    let list = Mut List(first)
    list.add(second)
    return list
}

//--- a missing named qualifier
// Missing the named `Mut` qualifier on the return ("must carry the `Mut`
// qualifier").
//~ error[fn-type-named:missing-qualifier]
fn Mut List<T>(first: T, second: T) -> List<T> => !first, !second {
    let list = Mut List(first)
    list.add(second)
    return list
}

//--- extra qualifiers
// Extra qualifiers beyond the named ones are allowed (named ⊆ return).
fn List<T>(first: T, second: T) -> Mut List<T> => !first, !second {
    let list = Mut List(first)
    list.add(second)
    return list
}

//--- provenance
// [fn-type-named] The provenance form: the name *is* a provenance
// qualifier, no base type. A `-> +Good T` establishment lifts into the
// constructor clause, so the named qualifier is carried there. (`Good`/`Bad`
// were `Ok`/`Err`, which std declares.)
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T

constructor fn Good.new<T canbe linear>(value: T) [] -> +Good T => !value {
    return value
}

// The return carries a *different* provenance tag than the name demands.
//~ error[ctor-fn:return]
constructor fn Bad.new<T canbe linear>(value: T) [] -> +Good T => !value {
    return value
}

// [deduce-conditional] A `-> list is NonEmpty` fn returns Bool; its body
// must prove the claim on the `true` path. Over std's own `NonEmpty`.
fn non_empty<T>(list: List<T>) -> list is NonEmpty => list {
    return list is NonEmpty
}

// A `return true` that proves nothing is refused ("claims `list is
// NonEmpty`, but nothing on this path proved it").
fn non_empty_lies<T>(list: List<T>) -> list is NonEmpty => list {
    //~ error[deduce-conditional:unproven]
    return true
}

// The subject must be a kept parameter ("moves it").
//~ error[deduce-conditional:moved]
fn non_empty_moved<T>(list: List<T>) -> list is NonEmpty => !list {
    return list is NonEmpty
}
