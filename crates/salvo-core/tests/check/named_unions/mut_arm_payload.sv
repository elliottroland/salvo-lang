// [union-claim] A `Mut` at the top of an arm's payload stays in the payload,
// tagged (`Got Mut A`) or not (`Mut A | Busy`): the arm is read and written
// through as the payload is, and a write through it lands in the value the
// union holds. `Mut` deeper in a tag's payload is not read through yet.

//--- a_mut_payload_is_written_through_its_arm
struct A canbe Mut { xs: Mut List<Int> }
struct Busy {}
type Slot = Got Mut A | Wait Busy
type Taken = Mut A | Busy

fn fill(s: Slot) [] -> None {
    if s is Got a {
        add(a.xs, 1)
    }
    when s {
        is Got s_got { add(s_got.xs, 2) }
        is Wait { }
    }
}

fn take(t: Taken) [] -> Int {
    if t is A t_a {
        //~ type[Mut A in t]
        type?(t)
        add(t_a.xs, 3)
        return size(t_a.xs)
    }
    return 0
}

fn make() [] -> Slot {
    return Got(Mut A { xs: Mut List() })
}

fn whole(full: Bool) [] -> Taken {
    if full {
        return Mut A { xs: Mut List(1) }
    }
    return Busy {}
}

//--- a_payload_without_mut_is_read_only
struct P { n: Int }
type Verdict<T> = Good T | Bad Str

fn write(v: Verdict<List<Int>>) [] -> None {
    if v is Good {
        //~ error[call-resolve:no-overload]
        add(v, 3)
    }
}

fn write_through(v: Good Mut List<Int> | Bad Str) [] -> None {
    if v is Good v_good {
        add(v_good, 3)
    }
}

//--- mut_below_the_top_of_a_tag_is_the_plain_payloads
// A tag is erased at run time, so a payload with a `Mut` below its top is the plain one's.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn element(x: Good List<Mut P> | Bad Str) [] -> Int { return 1 }

fn in_a_tuple(x: Good (Int, Mut P) | Bad Str) [] -> Int { return 1 }
