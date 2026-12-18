// [comptime-union-anonymous] A comptime fn over a union is stamped at a named
// union and at one written out alike; `T.name` is the name, or `None` for a
// union written out, tested in a head.
struct Manual { note: Str }
struct Imported { feed: Str }
type Source = Manual | Imported

comptime fn named_only<T is Union>(value: T) [] -> Str => value {
    [if T.name !is None] {
        return "named"
    } else {
        refuse!("`named_only` needs a named union")
    }
}

fn for_source(value: Source) [] -> Str by named_only
//~ error[comptime-refuse:refused]
fn for_written(value: Manual | Imported) [] -> Str by named_only
//~ error[comptime-refuse:refused]
fn for_optional(value: Manual?) [] -> Str by named_only

// A union written out over the declaration's own type parameter is not
// stamped at.
comptime fn arms<T is Union>(value: T) [] -> Int => value {
    return 0
}

//~ error[union-set:untagged-variable]
//~ error[fn-by:generic-union]
fn over_generic<V>(value: V | Manual) [] -> Int by arms
