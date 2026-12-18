// [assign-tuple] [type-query] What a tuple assignment leaves each place
// reading: a variable reads its new value's type, as after a single
// assignment, and every place's old value is gone before any new one is in,
// so a claim about an old value falls, from the values written too.

struct Cursor(r) canbe Mut {
    str: Str in r
    pos: Idx(str) Int
}

fn a_variable_reads_its_new_value() [] -> None {
    let o: Int? = None
    let s = ""
    (o, s) = (5, "x")
    //~ type[Int]
    type?(o)
    type!(o: Int)
    let _r = "${o} ${s}"
}

// A narrowed local is written as a single assignment writes it.
fn a_narrowed_local(start: Int?) [] -> None => start {
    let o = start
    let k = 0
    if o is Int o_int {
        (o, k) = (o_int + 1, 2)
        //~ type[Int]
        type?(o)
        (o, k) = (None, 3)
        //~ type[None]
        type?(o)
    }
    //~ type[Int?]
    type?(o)
    let _r = k
}

// A swap moves the claim with the value.
fn a_swap_of_claimed_locals(s: Str) [] -> None => s {
    let i = 0 as! Idx(s)
    let j = 1
    (i, j) = (j, i)
    //~ type[Int]
    type?(i)
    //~ type[Idx(s) Int]
    type?(j)
    let _r = i + j
}

// A claim about a value the assignment replaces falls, whichever place
// holds it.
fn a_claim_about_an_old_value(a: Str, b: Str) [] -> None => a, !b {
    let x = a
    let i = 0
    (x, i) = (b, 0 as! Idx(x))
    //~ type[Int]
    type?(i)
    let _r = "${x} ${i}"
}

// A local's claim about a field the assignment rewrites falls; the field
// reads its new pair.
fn a_field_pair_rewritten(c: Mut Cursor(?r), s: Str) [] -> None => c: Mut, s {
    let _k = c.pos
    //~ type[Idx(c.str) Int]
    type?(_k)
    (c.str, c.pos) = (s, 0 as! Idx(s))
    //~ type[Int]
    type?(_k)
    //~ type[Idx(c.str) Int]
    type?(c.pos)
}

// [qual-depend-field] A write of a field, of one place or of several, ends
// the locals' claims about it; a claim about another field stays.
struct Two canbe Mut {
    s: Str
    t: Str
}

fn a_field_write_ends_a_local_claim(two: Mut Two, other: Str) [] -> None => two: Mut, !other {
    let _i = 0 as! Idx(two.s)
    let _j = 0 as! Idx(two.t)
    two.s = other
    //~ type[Int]
    type?(_i)
    //~ type[Idx(two.t) Int]
    type?(_j)
    (two.t, two.s) = ("t", "s")
    //~ type[Int]
    type?(_j)
}

fn main() {}
