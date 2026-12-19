// Leaving a block early, and releasing what you hold: `throw`/`try` for
// leaving with a message, linearity for making sure nothing is left open.
//
// The two belong together. `throw` is the earliest exit there is, and a
// resource-holding function has to be right on that path too — so the checker
// is what pairs them: a linear value still owed at any exit is an error, and a
// throw is an exit.
//
// There is no `defer` (removed 2026-09-10): a release written once and spliced
// at every exit was the *partial* answer to this, and linearity is the full
// one — it checks the obligation rather than discharging it behind your back.
// The cost is visible below: `close` appears on each path, and the order of
// the work has to put the release before anything that may throw.

// ===== 1. a resource that cannot be forgotten =====
//
// `linear struct` says every value of this type carries a use obligation,
// discharged by any fn in this file that consumes one — here, `close`.
// Forgetting it on any path is a compile error naming the value and the
// dischargers.
// Non-resumption is imported, not implicit: a program that never throws
// never links it [mod-import-module].
import std/throw/

linear struct FileHandle {
    // What was opened, for the trace this example prints.
    name: Str
}

fn open_file(name: Str) [Console] -> FileHandle => !name {
    println("1. open ${name}")
    return FileHandle { name: name }
}

// The discharge: a same-file fn that consumes its parameter. Inside it the
// obligation still has to end — `discard` is the terminal, legal only here.
fn close(handle: FileHandle) [Console] -> None => !handle {
    println("1. close ${handle.name}")
}

// Two exits, two releases. Leave one out and the compiler says which path
// leaks: "`handle` still owns a linear value when it goes out of scope".
fn read_size(name: Str, want: Int) [Console] -> Int => !name {
    let there_is = size(name)
    let handle = open_file(name)
    if want > there_is {
        println("1. asked for more than there is")
        close(handle)
        return there_is
    }
    close(handle)
    return want
}

// ===== 2. leaving early with a message: `throw` =====
//
// A function that may leave early declares `[Throw<Str>]` and keeps its own
// return type — `throw` returns `Never`, the bottom type, so the frames in
// between say nothing about it. There is no handler and no `catch`: the
// delimiter is `try`.
fn parse_port(text: Str) [Throw<Str>] -> Int => text {
    let n = parse_int(text)
    if n is None {
        throw("not a number: ${text}")
    }
    let Some n_some = n
    if n_some < 1 {
        throw("port must be positive")
    }
    return n_some
}

// An intermediate frame only *inherits* the effect: nothing here mentions the
// outcome, and nothing here is a `?`-style forward — the call is an ordinary
// call.
fn port_of(config: Str) [Throw<Str>] -> Int => config {
    let port = parse_port(config)
    return port * 1
}

// A resource *and* a throwing call in one function, which is the interaction
// worth seeing. The code after `parse_port` does not run on the throw path, so
// holding the handle across it is rejected — the release has to come first.
// `copy` is what lets the name outlive the handle: a plain binding would share
// its fate and die with it.
fn port_from_file(name: Str, text: Str) [Console, Throw<Str>] -> Int => !name, text {
    let handle = open_file(name)
    let from = copy(handle.name)
    close(handle)
    println("2. reading a port out of ${from}")
    return parse_port(text)
}

// Messages need not be strings: `StrOrInt` is a named union, and a `Str` or an
// `Int` thrown into it becomes its arm.
fn strict_port(text: Str) [Throw<StrOrInt>] -> Int => text {
    if size(text) == 0 {
        throw("empty")
    }
    let n = parse_int(text)
    if n is None {
        throw(size(text))
    }
    let Some n_some2 = n
    return n_some2
}

// ===== 3. the delimiter: `try` =====
//
// `try { ... }` is a compiler intrinsic rather than an effect — there is no
// `Try` to declare and no handler to register. Its value is a `Result<T, M>`,
// so `when` reads it like any result.
fn report(label: Str, config: Str) [Console] -> None => label, config {
    let outcome = try {
        port_of(config)
    }
    when outcome {
        is Ok outcome_ok {
            println("3. ${label}: port ${outcome_ok}")
        }
        is Err outcome_err {
            println("3. ${label}: rejected — ${outcome_err}")
        }
    }
}

fn main() [use] {
    use StdConsole()

    let small = read_size("notes.txt", 3)
    println("1. read ${small}")
    let clamped = read_size("notes.txt", 99)
    println("1. read ${clamped}")

    report("good", "8080")
    report("bad", "http")

    // The throw path with a resource in the same function: the handle is
    // already closed when the throw happens, and the outcome arrives at the
    // delimiter.
    let guarded = try {
        port_from_file("ports.txt", "-1")
    }
    when guarded {
        is Ok guarded_ok {
            println("3. guarded: ${guarded_ok}")
        }
        is Err guarded_err {
            println("3. guarded: rejected — ${guarded_err}")
        }
    }

    // A union message: the `Err` arm holds a `StrOrInt`, and the union
    // inside it is read by binding it at the inner type.
    let mixed = try {
        strict_port("")
    }
    when mixed {
        is Ok mixed_ok {
            println("3. mixed: ${mixed_ok}")
        }
        is Err mixed_err {
            let why: Str | Int = mixed_err
            when why {
                is Str why_str {
                    println("3. mixed: message ${why_str}")
                }
                is Int why_int {
                    println("3. mixed: length ${why_int}")
                }
            }
        }
    }

    // A nested delimiter does not swallow an outer throw: the inner `try`
    // catches only what its own body throws.
    let outer = try {
        let inner = try {
            parse_port("nope")
        }
        when inner {
            is Ok inner_ok {
                let got: Int = inner_ok
                got
            }
            is Err inner_err {
                println("3. inner caught: ${inner_err}")
                parse_port("also nope")
            }
        }
    }
    when outer {
        is Ok outer_ok {
            println("3. outer: ${outer_ok}")
        }
        is Err outer_err {
            println("3. outer caught: ${outer_err}")
        }
    }
}

type StrOrInt = Str | Int
