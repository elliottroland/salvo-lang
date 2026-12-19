// [qual-refn-match] A refinement's target is written as a call writes a name.
// A namespace in it narrows the functions it considers; a bare name reaches
// the namespaced functions of that name too. Each case shows which `push` a
// refinement reached by whether the claim holds after the call.

//--- a namespace in the target narrows the domain
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Outer.Inner.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    refn Bag.push(b: Mut Bag, n: Int) => b: +Full
}

fn take(b: Full Bag) [] -> Int {
    return b.n
}

fn named(b: Mut Bag) [] -> Int {
    Bag.push(b, 1)
    return take(b)
}

fn other_namespace(b: Mut Bag) [] -> Int {
    Sack.push(b, 1)
    //~ error[call-resolve:no-overload]
    return take(b)
}

fn top_level(b: Mut Bag) [] -> Int {
    let _r = /push(b, 1)
    //~ error[call-resolve:no-overload]
    return take(b)
}

fn nested(b: Mut Bag) [] -> Int {
    Outer.Inner.push(b, 1)
    //~ error[call-resolve:no-overload]
    return take(b)
}

//--- any suffix of a full name is a target
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Outer.Inner.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    refn Inner.push(b: Mut Bag, n: Int) => b: +Full
}

fn take(b: Full Bag) [] -> Int {
    return b.n
}

fn nested(b: Mut Bag) [] -> Int {
    Outer.Inner.push(b, 1)
    return take(b)
}

fn full_name(b: Mut Bag) [] -> Int {
    Outer.Inner.push(b, 1)
    return take(b)
}

fn not_reached(b: Mut Bag) [] -> Int {
    Bag.push(b, 1)
    //~ error[call-resolve:no-overload]
    return take(b)
}

//--- a bare target matches every function of the name, namespaced or not
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Outer.Inner.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    refn push(b: Mut Bag, n: Int) => b: +Full
}

fn take(b: Full Bag) [] -> Int {
    return b.n
}

fn in_bag(b: Mut Bag) [] -> Int {
    Bag.push(b, 1)
    return take(b)
}

fn in_sack(b: Mut Bag) [] -> Int {
    Sack.push(b, 1)
    return take(b)
}

fn in_top(b: Mut Bag) [] -> Int {
    let _r = /push(b, 1)
    return take(b)
}

fn in_nested(b: Mut Bag) [] -> Int {
    Outer.Inner.push(b, 1)
    return take(b)
}

//--- a namespace that holds no such function is an error
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Outer.Inner.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    //~ error[qual-refn-match:no-function]
    refn Basket.push(b: Mut Bag, n: Int) => b: +Full
}

//--- a namespace whose functions the parameters do not fit is an error
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Outer.Inner.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    //~ error[qual-refn-match:no-overload]
    refn Bag.push(b: Mut Bag, n: Int, extra: Int) => b: +Full
}

//--- the same refinement twice in one owner is an error, one that differs is not
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Outer.Inner.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    refn Bag.push(b: Mut Bag, n: Int) => b: +Full
    //~ error[qual-refn:duplicate]
    refn Bag.push(b: Mut Bag, n: Int) => b: +Full
    refn Sack.push(b: Mut Bag, n: Int) => b: +Full
    refn push(b: Mut Bag, n: Int) => b: +Full
}

//--- a module and a namespace together scope a target
// FILE: shop.sv
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

export fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}
// FILE: main.sv
import shop/Bag
import shop/Bag.push

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    refn shop/Bag.push(b: Mut Bag, n: Int) => b: +Full
}

fn take(b: Full Bag) [] -> Int {
    return b.n
}

fn run(b: Mut Bag) [] -> Int {
    Bag.push(b, 1)
    return take(b)
}

//--- a module that holds no such function matches nothing
// FILE: shop.sv
export struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

struct Outer {
    n: Int
}

export fn Bag.push(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}
// FILE: main.sv
import shop/Bag

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }

    //~ error[qual-refn-match:no-overload]
    refn other/Bag.push(b: Mut Bag, n: Int) => b: +Full
}
