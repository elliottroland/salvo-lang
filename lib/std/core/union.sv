// The equality and hash of an optional value, `T?`: what `a == b` calls when
// an operand can be `None`, and what keys a `Set<Int?>` or a `Map<Str?, V>`.
// Both go through `T`'s own `eq` and `hash`, found at the call site.
//
// ```
// let none: Int? = None
// let three: Int? = 3
// let a = none == None                                 // true
// let b = three == 3                                   // true
// let c = none == three                                // false
// let seen = Mut Set<Int?>()
// add(seen, None)
// add(seen, 3)
// let n = size(seen)                                   // 2
// ```
//
// **A `None` equals only `None`.** Comparing a `Str?` with a `Str` needs no
// narrowing first, and when both operands are certainly present the type's
// own `eq` is the more specific overload and is what `==` calls.
//
// **Why here.** An operator on a union is declared in a file that defines
// every one of its arms, so `eq(a: Json?, b: Json?)` belongs with `Json`'s
// arms and no file changes what `==` means on a union of arms it does not
// declare. `None` is nobody's arm, so the one operator that holds for every
// `T?` lives in this module, the one exception to that rule. std declares
// no other operator on a union: a union compares only once it is given an
// `eq` of its own.
// @compilerrules [union-arm-home]

// Whether two possibly-absent values are equal: both `None`, or both
// present and equal by their type's own `eq`. What `a == b` calls when an
// operand can be `None`.
//
// ```
// let text = "a false start"
// let word = substr(text, 2, 7)                       // a slice of text
// let found = "false" == word                          // true
// let none: Int? = None
// let both = none == None                              // true
// let mixed = none == 3                                // false
// ```
//
// @param eq  found at the call site: the equality of present values
// @compilerrules [op-equality, op-optional-operand, op-unique-shape, union-arm-home]
export fn eq<T>(a: T?, b: T?, ?eq: (T, T) -> Bool) -> Bool
=> a, b, eq {
    if a is Some a_some {
        if b is Some b_some {
            return a_some == b_some
        }
        return false
    }
    return b is None
}

// The hash of a possibly-absent value: `0` for `None`, and the value's own
// `hash` when it is present. It agrees with the `==` of two optionals, so an
// `Int?` or a `Str?` is a `Set` element or a `Map` key like its type.
//
// A present value that also hashes to `0` shares the bucket with `None`,
// which costs a comparison and nothing else: `eq` tells the two apart.
//
// ```
// let seen = Mut Set<Int?>()
// add(seen, None)
// add(seen, 3)
// let has_none = contains(seen, None)                  // true
// ```
//
// @param hash  found at the call site: the hash of a present value
// @compilerrules [col-hashed-ordered, col-key-eligible, type-slot-resolve, union-arm-home]
export fn hash<T>(value: T?, ?hash: (x: T) -> Long) [] -> Long => value {
    if value is Some value_some {
        return hash(value_some)
    }
    return 0L
}
