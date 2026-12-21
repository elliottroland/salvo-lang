// ===== a member name within one effect, and across effects =====

// [effect-member-unique] [fn-unique] A member name is unique within its
// effect, whatever its parameters: the members are the functions of the
// effect's namespace, so two `close` members differ by name. What an
// exact duplicate gets stays its own error, naming the same name taking the
// same types.
effect Twice {
    fn close(handle: Int) -> Str
    //~ error[effect-member-unique:duplicate]
    fn close(handle: Int) -> Int
}

effect Pipe {
    fn close(handle: Int) -> Str
    //~ error[fn-unique:duplicate-name]
    fn close(handle: Str) -> Str => handle
}

// An arity alone does not tell two members apart either.
effect Clock {
    fn now() -> Int
    //~ error[fn-unique:duplicate-name]
    fn now(offset: Int) -> Int
}

// [effect-member-overload] Across effects the name may recur, so a call is
// told apart by which effect has an instance in scope, and a selector picks
// the effect [effect-at]; the argument types still choose when both are
// available.
struct InFile { id: Int }
struct OutFile { id: Int }

effect Fs {
    fn close(f: OutFile) -> Int => !f
}

effect Net {
    fn close(socket: Int) -> Str
}

fn shut(b: OutFile) [Fs] -> Str => !b {
    let code = close(b)
    return "${code}"
}

fn shut_both(a: OutFile) [Fs, Net] -> Str => !a {
    let code = Fs.close(a)
    let msg = Net.close(7)
    return "${code}${msg}"
}

fn by_the_arguments(a: OutFile) [Fs, Net] -> Str => !a {
    let code = close(a)
    let msg = close(7)
    return "${code}${msg}"
}

// [effect-member-overload] An argument no member takes is the call's error,
// naming what was passed ("no matching overload for `close(Int)`") — not a
// silent pick of the first one [backend-never-wrong].
fn shut_nothing() [Fs] -> Str {
    //~ error[call-resolve:no-overload]
    return "${close(7)}"
}
