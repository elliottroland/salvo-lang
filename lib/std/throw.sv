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
// **Where a failure came from.** A failure carries the path it travelled: the
// `throw` that started it, each call that passed it on, and the `try` that
// caught it. The caught `Err` keeps that path, hidden from equality, hashing,
// ordering and `when`, and `ErrorTrace.from` reads it.
//
// ```
// fn read_port(text: Str) [Throw<Str>] -> Int {
//     let n = parse_int(text)
//     if n is Some port { return port }
//     throw("not a number: ${text}")
// }
//
// fn load(text: Str) [Throw<Str>] -> Int {
//     let result = try { read_port(text) }
//     when result {
//         is Ok port { return port }
//         // a new message whose cause is the failure that was caught
//         is Err why { throw("bad config: ${why}", cause = result) }
//     }
// }
//
// fn show() [Console] -> None {
//     let outcome = try { load("80x") }
//     println(ErrorTrace.from(outcome)?.to_str() ?: "no trace")
// }
// ```
//
// `throw(m)` starts a trace, `r ?: throw(_)` continues the trace of `r`, and
// `throw(m, cause = r)` starts a trace whose cause is the trace of `r`. The
// trace is recorded on the failure path only, and its text is the same on
// both backends.
//
// **Bounded.** A trace of up to 64 elements is kept whole; a longer one
// keeps the innermost 16 and the outermost 47 and counts the rest in
// `omitted`. A chain of causes keeps the 16 newest. A recursion a million calls
// deep stores 63 elements.
//
// **Not on every `Result`.** A `Result` written by hand (`Err "x"`), the free
// union `Ok T | Err E` and a `Result` that was encoded for another node have no
// trace; `ErrorTrace.from` answers `None` for them.
//
// For failures a caller should handle at the call, return an
// `Result<T, E>` instead ([std/core/result/]). Not part of
// `std.core`, so it is imported: `import std/throw/`.
// @compilerrules [throw, throw-try, mod-import-module, error-trace]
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
    //
    // The throw starts a trace, except `r ?: throw(_)`, which
    // continues the trace of `r` (and starts one when `r` is an `Err` written
    // by hand, with a `Thrown` element at that line). `cause = r` names a `Result` whose trace
    // becomes the cause of the new one:
    //
    // ```
    // fn read_port(text: Str) [Throw<Str>] -> Int => text {
    //     if Int.from_str(text) is Some port { return port }
    //     throw("not a number: ${text}")
    // }
    //
    // fn load(text: Str) [Throw<Str>] -> Int {
    //     let result = try { read_port(text) }
    //     when result {
    //         is Ok port { return port }
    //         is Err why { throw("bad config: ${why}", cause = result) }
    //     }
    // }
    // ```
    //
    // `cause` is a named argument and accepts any `Result`, whatever its value
    // type and error row. It reads the `Result` without consuming it, and a
    // cause that carries no trace (an `Ok`, or an `Err` written by hand) adds
    // none. A `Result` whose payload is linear cannot be a cause while that
    // payload is live.
    // @compilerrules [error-trace-cause]
    fn throw(message: ...M) -> Never => !message
}

// The tags are written self-qualified so that a project type of one of their names
// (`struct Thrown`) cannot take the name from the tag: std sees only std.

// What an element of an error trace records.
//
// `Thrown` is the `throw` that started the trace, `Called` a call that passed
// the failure on, `Caught` the `try` that caught it, `Rethrown` an
// `r ?: throw(_)` that continued the trace of `r`, and `Returned` a `return`
// or final expression that handed the failing `Result` to its caller. They
// print as `thrown`, `called`, `caught`, `rethrown` and `returned`.
//
// ```
// fn word(kind: ErrorTraceElementKind) [] -> Str => kind {
//     return when kind {
//         is Thrown { "thrown" }
//         is Called { "passed on" }
//         is Caught { "caught" }
//         is Rethrown { "thrown again" }
//         is Returned { "handed back" }
//     }
// }
// ```
// @compilerrules [error-trace-element]
export type ErrorTraceElementKind = ErrorTraceElementKind.Thrown | ErrorTraceElementKind.Called | ErrorTraceElementKind.Caught | ErrorTraceElementKind.Rethrown | ErrorTraceElementKind.Returned

// One place a failure passed through: what happened there, where, and in
// which function.
//
// The place is `module:line:col`, with `/` between the segments of the module
// (`std/core/list:153:12`); the test annex of `config` is `config/test`. A
// lambda's function is `<function>.<lambda>`, and a test body's is
// `test "name"`.
//
// ```
// fn first_place(t: ErrorTrace) [] -> Str => t {
//     let element = t.elements.get(0) ?: return "none"
//     return "${element.at} in ${element.function}"    // config:6:5 in config/read_port
// }
// ```
// @compilerrules [error-trace-element]
export struct ErrorTraceElement {
    // What happened at this place.
    kind: ErrorTraceElementKind
    // The place, `module:line:col`.
    at: Str
    // The full name of the function that holds the place.
    function: Str
}

// The path a failure travelled, innermost element first, and the trace of the
// failure it was chained to, if any.
//
// `elements` holds a trace of up to 64 elements whole; a longer trace keeps
// the innermost 16 and the outermost 47.
// `omitted` counts the elements dropped between them, so a trace of 10 003
// recorded elements has 63 in `elements` and 9 940 in `omitted`. A chain of
// causes keeps the 16 newest; `causes_omitted` counts the older ones dropped.
// A trace is immutable, and copying one shares it.
//
// ```
// fn depth(t: ErrorTrace) [] -> Int => t {
//     return t.elements.size() + t.omitted
// }
// ```
// @compilerrules [error-trace-read]
export struct ErrorTrace {
    // The elements kept, innermost first.
    elements: List<ErrorTraceElement>
    // How many elements were recorded but not kept.
    omitted: Int
    // The trace of the failure this one was chained to with `cause =`.
    cause: ErrorTrace?
    // How many older causes of the chain were not kept.
    causes_omitted: Int
}

// The trace of a `Result`'s failure: `Some` for an `Err` that was thrown and
// caught, `None` for an `Ok` and for an `Err` written by hand.
//
// A `Result` made by a `try` carries the path its failure travelled. One built
// with `Err(x)`, converted into the free union `Ok T | Err E`, or sent to
// an actor on another node has none. The call does not consume `r`.
//
// ```
// fn load(text: Str) [Throw<Str>] -> Int => text {
//     if size(text) == 0 { throw("empty") }
//     return size(text)
// }
//
// fn show() [Console] -> None {
//     let thrown = try { load("") }
//     let by_hand: Result<Int, Str> = Err "empty"
//     println("${ErrorTrace.from(thrown) is ErrorTrace}")     // true
//     println("${ErrorTrace.from(by_hand) is ErrorTrace}")    // false
// }
// ```
//
// @param r        the `Result` to read; any value type and error row
// @returns        the trace, or `None` when `r` carries none
// @compilerrules [error-trace-read]
export intrinsic fn ErrorTrace.from<T, ...E>(r: Result<T, ...E>) [] -> ErrorTrace? => r

// A trace as a backend's runtime gives it, flat: `$` and the count of causes
// not kept, then per section (each cause, oldest first, then the trace itself)
// `#`, the count of elements not kept, and three strings per element (its
// kind's word, its place, its function); `None` for no trace. A backend's
// lowering of `ErrorTrace.from` calls it with what its runtime holds, so the
// structs are built once, here. The sections are read in order, each built
// over the one before it.
// @compilerrules [error-trace-read]
fn error_trace_of_parts(parts: List<Str>?) [] -> ErrorTrace? => !parts {
    let all = parts ?: return None
    let built: ErrorTrace? = None
    let elements = Mut List<ErrorTraceElement>()
    let omitted = 0
    let causes_omitted = 0
    let in_section = false
    // What the next part is: 0 a marker, 1 the causes' count, 2 a section's count, 3 a kind,
    // 4 a place, 5 a function.
    let next = 0
    let kind: ErrorTraceElementKind = Thrown
    let at = ""
    for part in all {
        when {
            next == 1 {
                causes_omitted = Int.from_str(part) ?: 0
                next = 0
            }
            next == 2 {
                omitted = Int.from_str(part) ?: 0
                next = 3
            }
            next == 3 && part == "#" {
                built = ErrorTrace { elements, omitted, cause: built, causes_omitted: 0 }
                elements = Mut List<ErrorTraceElement>()
                next = 2
            }
            next == 3 {
                kind = element_kind(part)
                next = 4
            }
            next == 4 {
                at = copy(part)
                next = 5
            }
            next == 5 {
                add(elements, ErrorTraceElement { kind: copy(kind), at, function: copy(part) })
                at = ""
                next = 3
            }
            part == "$" {
                next = 1
            }
            else {
                in_section = true
                next = 2
            }
        }
    }
    if !in_section {
        return None
    }
    return ErrorTrace { elements, omitted, cause: built, causes_omitted }
}

// The kind of an element, by the word the runtime gives it.
fn element_kind(word: Str) [] -> ErrorTraceElementKind => word {
    if word == "called" {
        return Called
    }
    if word == "caught" {
        return Caught
    }
    if word == "rethrown" {
        return Rethrown
    }
    if word == "returned" {
        return Returned
    }
    return Thrown
}


// The report text of a trace: one line per element, then `caused by:` and the
// lines of its cause.
//
// Each line is the element's kind, its place and `in` with its function, in
// three columns: the kind is padded to ten characters and the place to the
// longest place of the trace plus two. Elements that were not kept show as
// one line, `... 9940 elements ...`, where they were dropped (`... 1 element
// ...` for one); causes that were not kept as `... 2 causes ...` at the end
// (`... 1 cause ...` for one). `caused by:` and these lines are flush left.
// The text is ASCII only, has no trailing newline, and is the same on both
// backends.
//
// ```
// fn show(t: ErrorTrace) [Console] -> None {
//     println(t.to_str())
//     // thrown    config:6:5        in config/read_port
//     // called    config:10:12      in config/load
//     // called    config/test:2:16  in test "loads a port"
// }
// ```
// @compilerrules [error-trace-read]
export fn ErrorTrace.to_str(trace: ErrorTrace) [] -> Str => trace {
    let out = Mut Str()
    write_section(out, trace)
    if trace.causes_omitted > 0 {
        add_line(out, "... ${trace.causes_omitted} ${plural(trace.causes_omitted, "cause", "causes")} ...")
    }
    return out
}

fn plural(n: Int, one: Str, many: Str) [] -> Str => n, one, many {
    if n == 1 {
        return copy(one)
    }
    return copy(many)
}

fn add_line(out: Mut Str, text: Str) [] -> None => out: Mut, text {
    if size(out) > 0 {
        append(out, "\n")
    }
    append(out, text)
}

fn padded(text: Str, width: Int) [] -> Str => text, width {
    return "${text}${repeat(" ", width - size(text))}"
}

fn kind_word(kind: ErrorTraceElementKind) [] -> Str => kind {
    return when kind {
        is Thrown { "thrown" }
        is Called { "called" }
        is Caught { "caught" }
        is Rethrown { "rethrown" }
        is Returned { "returned" }
    }
}

// The lines of one trace, then `caused by:` and the lines of its cause.
fn write_section(out: Mut Str, trace: ErrorTrace) [] -> None => out: Mut, trace {
    let width = 0
    for element in trace.elements {
        if size(element.at) > width {
            width = size(element.at)
        }
    }
    width = width + 2
    let i = 0
    for element in trace.elements {
        if i == 16 && trace.omitted > 0 {
            add_line(out, "... ${trace.omitted} ${plural(trace.omitted, "element", "elements")} ...")
        }
        add_line(out, "${padded(kind_word(element.kind), 10)}${padded(element.at, width)}in ${element.function}")
        i = i + 1
    }
    if i <= 16 && trace.omitted > 0 {
        add_line(out, "... ${trace.omitted} ${plural(trace.omitted, "element", "elements")} ...")
    }
    if trace.cause is Some cause {
        add_line(out, "caused by:")
        write_section(out, cause)
    }
}
