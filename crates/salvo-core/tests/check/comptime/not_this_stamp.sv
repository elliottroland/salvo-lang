// [comptime-site-self] `name@[site](…)` never resolves to the function being stamped:
// its own candidates leave the stamp out, and `name@[site canbe self](…)` puts it
// back. Implicit fills reached through the function the call picks are resolved
// apart, so a recursive type's derived function still recurses through its
// containers.

//--- an_arm_without_its_own_function_has_nothing_to_call
// The stamp's call at arm `B` would be the stamp itself, which `@[site]` leaves
// out: no `same` takes a `U.B`.
struct A {
    v: Int
}

struct B {
    w: Int
}

fn same(a: A, b: A) [] -> Bool => a, b {
    return a.v == b.v
}

comptime fn same<T is Union>(a: T, b: T) [] -> Bool => a, b {
    [when a] {
        [x] {
            [when b] {
                [y] {
                    [if x.index == y.index] {
                        return same@[site](a, b)
                    } else {
                        return false
                    }
                }
            }
        }
    }
}

//~ error[call-resolve:no-overload]
type U = A | B

fn same(a: U, b: U) [] -> Bool => a, b by same

//--- canbe_self_lets_the_call_reach_the_stamp
// With `canbe self` the call at arm `B` reaches the stamp with the same values,
// which is the warning the compiler gives any such call.
struct A {
    v: Int
}

struct B {
    w: Int
}

fn same(a: A, b: A) [] -> Bool => a, b {
    return a.v == b.v
}

comptime fn same<T is Union>(a: T, b: T) [] -> Bool => a, b {
    [when a] {
        [x] {
            [when b] {
                [y] {
                    [if x.index == y.index] {
                        return same@[site canbe self](a, b)
                    } else {
                        return false
                    }
                }
            }
        }
    }
}

//~ warning[fn-recursion-same:same-values]
type U = A | B

fn same(a: U, b: U) [] -> Bool => a, b by same

//--- the_next_function_takes_the_arm
// `Pair`'s arm `Json` has no `eq` of its own: with the stamp left out,
// `Json?`'s takes it.
struct Num : Eq<self> by auto/ {
    value: Int
}

struct Nul {}

type Json = Num | Nul

fn eq(a: Json?, b: Json?) [] -> Bool => a, b {
    return true
}

type Pair = Json | Str

fn eq(a: Pair, b: Pair) [] -> Bool => a, b by auto/eq

//--- fills_through_a_container_still_reach_the_stamp
// `weight@[site](t.kids)` picks the `List` function, whose implicit `weight(T)`
// at `T = Tree` is the stamp: the exclusion is the call's own, so it recurses.
// So does std's derived `eq` on `Tree`.
struct Tree : Eq<self> by auto/ {
    kids: List<Tree>
}

fn weight<T>(xs: List<T>, ?weight: (x: T) -> Int) [] -> Int => xs {
    let n = 0
    for x in xs {
        n = n + weight(x)
    }
    return n
}

comptime fn weight<T is Struct>(t: T) [] -> Int => t {
    let n = 1
    [for field in T.fields] {
        n = n + weight@[site](t.[field])
    }
    return n
}

fn weight(t: Tree) [] -> Int => t by weight

fn count() [] -> Int {
    return weight(Tree { kids: List(Tree { kids: List<Tree>() }) })
}

//--- canbe_names_only_self
comptime fn same<T is Union>(a: T, b: T) [] -> Bool => a, b {
    [when a] {
        [x] {
            //~ error[comptime-hygiene:site-canbe]
            return same@[site canbe it](a, b)
        }
    }
}

//--- a_site_selector_as_a_value_leaves_out_the_stamp_too
// `same@[site]` passed as a function value never names the fn being stamped:
// no `same` is a `(B, B) -> Bool`.
struct A {
    v: Int
}

struct B {
    w: Int
}

fn same(a: A, b: A) [] -> Bool => a, b {
    return a.v == b.v
}

fn apply_eq(f: (U, U) -> Bool, a: U, b: U) [] -> Bool => f, a, b {
    return f(a, b)
}

comptime fn same<T is Union>(a: T, b: T) [] -> Bool => a, b {
    [when a] {
        [x] {
            [when b] {
                [y] {
                    [if x.index == y.index] {
                        return apply_eq@[site](same@[site], a, b)
                    } else {
                        return false
                    }
                }
            }
        }
    }
}

//~ error[call-resolve:no-overload]
//~ error[call-resolve:no-overload]
type U = A | B

fn same(a: U, b: U) [] -> Bool => a, b by same

//--- canbe_self_puts_the_stamp_back_as_a_value
// With `canbe self` the value is the stamp again, so the call fits and nothing is reported.
struct A {
    v: Int
}

struct B {
    w: Int
}

fn same(a: A, b: A) [] -> Bool => a, b {
    return a.v == b.v
}

fn apply_eq(f: (U, U) -> Bool, a: U, b: U) [] -> Bool => f, a, b {
    return f(a, b)
}

comptime fn same<T is Union>(a: T, b: T) [] -> Bool => a, b {
    [when a] {
        [x] {
            [when b] {
                [y] {
                    [if x.index == y.index] {
                        return apply_eq@[site](same@[site canbe self], a, b)
                    } else {
                        return false
                    }
                }
            }
        }
    }
}

type U = A | B

fn same(a: U, b: U) [] -> Bool => a, b by same
