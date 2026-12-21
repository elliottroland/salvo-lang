// [union-generic-arm-tag] A bare generic arm is named by its generated tag, with no type
// arguments, in `is`, `when` heads and `let` binders, on both backends.

//--- is_when_and_let_name_generic_arms
type U = List<Int> | Map<Str, Int> | Str

fn describe(u: U) -> Int {
    if u is List xs {
        return size(xs)
    }
    when u {
        is Map m {
            return size(m) + 10
        }
        is Str s {
            return size(s) + 100
        }
    }
}

fn first(u: U.List) -> Int {
    let List xs = u
    return size(xs)
}

fn narrowed(u: U) -> Int {
    if u is List {
        let List xs = u
        return size(xs) + 1000
    }
    return 0
}

fn typed(u: U) -> Int {
    if u is List<Int> xs {
        return size(xs)
    }
    return -1
}

fn main() [use] -> None {
    use StdConsole()
    let a: U = List(1, 2, 3)
    let b: U = Map("x": 1)
    let c: U = "hey"
    println(describe(a))
    println(describe(b))
    println(describe(c))
    println(narrowed(a))
    println(narrowed(c))
    println(typed(a))
    println(typed(b))
    let d: U.List = List(5, 6)
    println(first(d))
}
//= stdout
//= 3
//= 11
//= 103
//= 1003
//= 0
//= 3
//= -1
//= 2

//--- a_chain_reaches_a_generic_arm_in_a_payload
type Inner = List<Int> | Str
type R = Ok Inner | Err Str

fn deep(r: R) -> Int {
    if r is Ok List xs {
        return size(xs)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    let a: R = Ok List(1, 2)
    let b: R = Err "no"
    println(deep(a))
    println(deep(b))
}
//= stdout
//= 2
//= 0
