// [fn-reach] An effect is the namespace of its members: `Fs.close(h)` calls
// the member `close` of `Fs`, and the argument types choose among the
// overloads inside it, as `Fs.close(h)` does. A member written in full is
// also a value at a fn-typed position.

struct InFile {
    id: Int
}

struct OutFile {
    id: Int
}

effect Fs {
    fn close(f: InFile) -> Str => !f
    fn close(f: OutFile) -> Int => !f
}

effect Net {
    fn close(socket: Int) -> Str
}

// [fn-reach] The effect named in full picks the effect; the overload is the
// arguments'.
fn shut(a: InFile, b: OutFile) [Fs, Net] -> Str => !a, !b {
    let text = Fs.close(a)
    let code = Fs.close(b)
    let net = Net.close(7)
    return "${text}${code}${net}"
}

// [fn-reach] The same member through the receiver dot with its selector, still
// valid beside it.
fn shut_dot(a: InFile) [Fs] -> Str => !a {
    return a.(Fs.close)()
}

// [fn-reach] A member that no overload takes is the call's error, naming what
// was passed.
fn shut_nothing() [Fs] -> Str {
    //~ error[call-resolve:no-overload]
    return "${Fs.close("x")}"
}

// [fn-reach] A name the effect does not declare is no member of it.
fn shut_missing() [Fs] -> Int {
    //~ error[effect-at:no-member]
    return Fs.open(3)
}

// [fn-reach] A member as a value at a fn-typed position.
fn apply(f: (Int) -> Str) [] -> Str {
    return f(1)
}

fn member_value() [Net] -> Str {
    return apply(Net.close)
}

// [fn-value-select] [fn-overload-ambiguous] Two members of one effect that
// fit a position whose type variable is free are the ambiguity too, as two fns
// are.
effect Show {
    fn show(n: Int) -> Str
    fn show(s: Str) -> Str => s
}

fn takes<T>(f: (T) -> Str) [] -> Int {
    return 1
}

fn free_variable() [Show] -> Int {
    //~ error[effect-at:value-ambiguous]
    return takes(Show.show)
}
