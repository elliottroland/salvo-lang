// Throwing: leaving an enclosing `try` block with a message instead of a
// value, through any number of calls in between.
//
// A function that may throw says so in its effect list, `[Throw<Str>]`, and
// keeps its own return type, so the functions between the `throw` and the
// `try` need no result plumbing. The `try` block is built into the language;
// it evaluates to a [Result], `Result<T, M>`, whose `Err` arm holds what was
// thrown and which is told apart with `is` or `when` like any other.
//
// ```
// fn parse(line: Str) [Throw<Str>] -> Int => line {
//     if size(line) == 0 {
//         throw("empty line")                          // does not return
//     }
//     return size(line)
// }
//
// fn main() [use] -> None {
//     use StdConsole()
//     let outcome = try {
//         parse("") * 2
//     }
//     when outcome {
//         is Ok outcome_ok { println("doubled: ${outcome_ok}") }
//         is Err outcome_err { println("could not parse: ${outcome_err}") }   // printed
//     }
// }
// ```
//
// **Where a throw lands.** In the innermost enclosing `try`; there are no
// labelled throws. A function that calls one that throws either declares
// `[Throw<M>]` too, passing the throw on, or wraps the call in a `try`.
// `main` cannot declare `[Throw<M>]`, since there is no caller to receive
// the throw, and a `try` whose body cannot throw is an error.
//
// **No handler.** `Throw` is an effect, but it is not provided with `use`:
// the `try` block is what makes it available, and `use` of a handler for it
// is an error.
//
// **Linear values.** Nothing linear (a value that must be used exactly
// once, such as an open file) may be live across a call that may throw,
// since the code that would discharge it does not run on the throw path.
// Release it before the call, or move it into the call.
//
// For failures a caller should handle at the call, return an
// `Result<T, E>` instead ([std/core/result/]). Not part of
// `std.core`, so it is imported: `import std/throw/`.
// @compilerrules [throw, throw-try, mod-import-module]
//
// @compilerknown

// The effect a function declares to be allowed to throw messages of type
// `M`: `[Throw<Str>]`. It is made available by an enclosing `try` block,
// never by `use`.
//
// `M` is a row: one type, or several named types the function may throw any
// of, `[Throw<ParseError | HttpError>]`. A call to a function declaring
// `[Throw<A>]` is allowed where `[Throw<B>]` is declared when every member of
// `A` is a member of `B`, and an effect list declares one `Throw`.
// @compilerrules [throw, throw-row]
// @compilerknown
export effect Throw<...M> {
    // Ends the enclosing `try` block, whose outcome becomes
    // `Err message`. It does not return: its type is `Never`, so nothing
    // after it runs. The message is moved into the outcome: a value of one
    // of the row's members, or the removed `Err` of a `Result` passed straight
    // on (`r ?: throw(_)`).
    fn throw(message: ...M) -> Never => !message
}
