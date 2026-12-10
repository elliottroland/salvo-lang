// [iter-option] A `next` answers `T?`: `for` binds the `Some` payload and ends at the outer
// `None`, so an iterator over optionals (`next -> Int??`) hands out `Int?`. An `iter fn`
// declares its element type and the compiler builds `next`'s optional. The legacy `Emitted T |
// Finished` protocol is still read by `for` and `iter fn` until it is removed.

//--- option_protocol
struct Countdown : Next<self, Int> canbe Mut {
    at: Int
}

fn next(c: Mut Countdown) [] -> Int? => c: Mut {
    if c.at <= 0 {
        return None
    }
    c.at = c.at - 1
    return c.at + 1
}

struct Holes : Next<self, Int?> canbe Mut {
    at: Int
}

fn next(h: Mut Holes) [] -> Int?? => h: Mut {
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

//--- legacy_protocol
struct Old : Next<self, Int> canbe Mut {
    at: Int
}

fn next(o: Mut Old) [] -> Emitted Int | Finished => o: Mut {
    if o.at <= 0 {
        return finished()
    }
    o.at = o.at - 1
    return emitted(o.at + 1)
}

iter fn old_halving(start: Int) -> Emitted Int | Finished {
    state OldHalving {
        at: Int = start
    }
    if at <= 0 {
        return finished()
    }
    let now = copy(at)
    at = at / 2
    return emitted(now)
}

fn main() [] -> None {
    let o = Mut Old { at: 3 }
    for _n in o {
        //~ type[Int]
        type?(_n)
    }
    for _k in old_halving(8) {
        //~ type[Int]
        type?(_k)
    }
}

//--- a_legacy_next_does_not_fill_an_option_step
struct Old : Next<self, Int> canbe Mut {
    at: Int
}

fn next(o: Mut Old) [] -> Emitted Int | Finished => o: Mut {
    if o.at <= 0 {
        return finished()
    }
    o.at = o.at - 1
    return emitted(o.at + 1)
}

fn main() [] -> None {
    let o = Mut Old { at: 3 }
    //~ error[implicit-resolve:no-fit]
    let _n = count(o)
}
