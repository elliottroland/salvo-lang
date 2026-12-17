// [union-literal-binder] A literal test takes a binder like any arm: it binds the payload of the
// run-time arm the literals are, the base type.

//--- literal_binders
type Speed = "fast" | "slow" | Num Int

fn one(m: Speed) [] -> Str {
    if m is "fast" s {
        return "${s}!"
    }
    return "other"
}

fn several(m: Speed) [] -> Str {
    if m is "fast" | "slow" s {
        return "${s}?"
    }
    return "num"
}

fn by_when(m: Speed) [] -> Str {
    return when m {
        is "fast" | "slow" t { "${t}#" }
        is Num n { "${n}" }
    }
}

fn main() [use] {
    use StdConsole()
    println(one("fast"))
    println(one("slow"))
    println(several("slow"))
    println(several(Num 3))
    println(by_when("fast"))
    println(by_when(Num 4))
}
//= stdout
//= fast!
//= other
//= slow?
//= num
//= fast#
//= 4
