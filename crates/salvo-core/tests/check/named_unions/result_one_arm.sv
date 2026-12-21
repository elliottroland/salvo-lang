// [result-type] [union-subset] R6 on std's `Result`: `Result.Ok Int` is the one-arm subset of
// `Result<Int, ?>`, its other argument inferred from what it annotates; a parameter's is
// inferred at the call, and a return type, a field or an alias with nothing to infer from is
// refused, asking for the full type.

//--- a_let_infers_the_other_argument
fn read(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn unwrapped(n: Int) [] -> Int {
    let r = read(n)
    if r !is Ok {
        return 0
    }
    let v: Result.Ok Int = r
    //~ type[Result.Ok Int]
    type?(v)
    //~ error[union-arm-reading:payload-read]
    return v
}

//--- a_pick_keeps_the_payload
// [pick-kept-binder] The kept value of a pick is the arm's payload.
fn read(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn unwrapped(n: Int) [] -> Int {
    let v = read(n) ?: return 0
    //~ type[Int]
    type?(v)
    return v
}

//--- overloads_by_tag
// As at `check/over/subjects.sv`: each call picks its overload by the arm's tag, though
// both arms hold a `Lines`.
linear struct Lines { name: Str }

fn Result.spend<E canbe linear>(l: Result<Lines, E>.Ok Lines) [] -> Int => !l { return 1 }
fn Lines.spend<T canbe linear>(l: Result<T, Lines>.Err Lines) [] -> Int => !l { return 2 }

fn pick(r: Result<Lines, Lines>) [] -> Int => !r {
    if r is Ok {
        return spend(r)
    }
    return spend(r)
}

//--- nothing_to_infer_from
//~ error[union-subset:open-argument]
fn no_full() [] -> Result.Ok Int {
    return Ok(1)
}

struct Holder {
    //~ error[union-subset:open-argument]
    held: Result.Ok Int
}

//~ error[union-subset:open-argument]
type Half = Result.Ok Int
