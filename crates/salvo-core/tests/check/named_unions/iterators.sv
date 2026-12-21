// [iter-option] A `next` answers `T?`: `for` binds the `Some` payload and ends at the outer
// `None`, so an iterator over optionals (`next -> Int??`) hands out `Int?`. An `iter fn`
// declares its element type and the compiler builds `next`'s optional.

//--- option_protocol
struct Countdown : Next<self, Int> canbe Mut {
    at: Int
}

fn Countdown.next(c: Mut Countdown) [] -> Int? => c: Mut {
    if c.at <= 0 {
        return None
    }
    c.at = c.at - 1
    return c.at + 1
}

struct Holes : Next<self, Int?> canbe Mut {
    at: Int
}

fn Holes.next(h: Mut Holes) [] -> Int?? => h: Mut {
    if h.at >= 3 {
        return None
    }
    h.at = h.at + 1
    if h.at == 2 {
        return Some None
    }
    return Some(Some h.at)
}

iter fn halving(start: Int) -> Int {
    state Halving {
        at: Int = start
    }
    if at <= 0 {
        return None
    }
    let now = copy(at)
    at = at / 2
    return now
}

iter fn maybes(n: Int) -> Int? {
    state Maybes {
        at: Int = 0
    }
    if at >= n {
        return None
    }
    at = at + 1
    if at == 1 {
        return Some None
    }
    return Some(Some at)
}

fn skip(c: Mut Countdown) [] -> Int? => c: Mut {
    if c.at <= 1 {
        return None
    }
    c.at = c.at - 2
    return c.at + 2
}

fn main() [] -> None {
    let c = Mut Countdown { at: 3 }
    for _n in c {
        //~ type[Int]
        type?(_n)
    }
    let h = Mut Holes { at: 0 }
    for _m in h {
        //~ type[Int?]
        type?(_m)
    }
    for _k in halving(8) {
        //~ type[Int]
        type?(_k)
    }
    for _q in maybes(3) {
        //~ type[Int?]
        type?(_q)
    }
    let d = Mut Countdown { at: 5 }
    for _s in skip(d) {
        //~ type[Int]
        type?(_s)
    }
    let _total = count(halving(8))
    let _each: List<Int?> = to_list(maybes(3))
}

//--- a_step_call_that_advances_nothing
fn head_of(xs: List<Int>) [] -> Int? => xs {
    return copy(get(xs, 0))
}

fn main() [] -> None {
    let xs = List(1, 2)
    //~ error[iter-step-call:advances-nothing]
    for _x in head_of(xs) {
    }
    let o: Int? = 3
    //~ error[iter-step-call:step-value]
    for _y in o {
    }
}
