// A value that may be missing. `Option<T>(s)` is the union
// `Some (T in s) ?| None`, and `T?` is how a program writes it: `Int?` is
// `Option<Int>`, an `Int` or `None`. The root `s` is the payload's: `(Str in xs)?`, an element of `xs`
// that may be missing, is `Option<Str>(xs)`. Every function that may fail to
// find something answers one (`get(xs, i)` is a `T?`), and `?:`, `?.` and `?>`
// take the `None` out.
//
// ```
// fn first_even(xs: List<Int>) -> Int? {
//     for x in xs {
//         if x % 2 == 0 { return x }
//     }
//     return None
// }
//
// fn run() -> Int {
//     let found = first_even(List(1, 3, 4))
//     return found ?: 0                              // 4
// }
// ```
//
// **`Some` is written only where lifting cannot decide.** A value of the payload
// type lifts into `Some` by itself (`let x: Int? = 3`), and `None` is the
// other arm. `Option<Option<Int>>` has the values `None`, `Some None` and
// `Some (Some 3)`; there the outer `None` is `None` and the inner one is
// written `Some None`.
//
// **`T?` over a union is an `Option` of it.** `Number?` is `Option<Number>`,
// not a union of `Number`'s arms and `None`, and `x is Int` on it tests
// `Some` and then `Int`.
// @compilerrules [option-arms]

// An `Int` or nothing, a `Str` or nothing: the type `T?`. `Some` holds the
// value and `None` is its absence; `?| None` marks the arm the `?`
// operators take out. The root `s` is where the value is viewed, when it is
// a view (`Option<Str>(xs)` is `(Str in xs)?`); left out, the value is its
// own.
// @compilerrules [option-arms]
// @compilerknown
export type Option<T>(s) = Some (T in s) ?| None

// Takes one level of `?` off an optional of an optional: `None` and `Some None`
// both become `None`, and `Some (Some 3)` becomes `Some 3`.
//
// ```
// fn lookup(xs: List<Int?>, i: Int) -> Int? {
//     return flat(get(xs, i))        // `get` answers an `Int??`
// }
// ```
// @compilerrules [option-arms]
export fn flat<T>(t: T??) -> T? => !t {
    return t ?: None
}
