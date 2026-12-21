//--- provenance
// [ctor-fn] The provenance form: the namespace is a provenance qualifier,
// no base type. A `-> +Good T` establishment lifts into the constructor
// clause, so the named qualifier is carried there.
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
