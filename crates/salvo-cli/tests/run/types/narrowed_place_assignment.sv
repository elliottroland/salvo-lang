// Assigning to a narrowed place [flow-place-invalidate].

//--- a_narrowed_field_is_assigned_at_its_declared_type
// Under `if p.surname is Str`, `p.surname = None` writes the field's declared
// `Str?`: the assignment ends the narrowing, as it does for a local. Found
// 2026-10-28: the assignment was refused as `None` into `Str`.
struct P canbe Mut {
    name: Str,
    surname: Str? = None
}

fn forget(p: Mut P) -> Str => p: Mut {
    if p.surname is Str p_surname {
        let was = "had ${p_surname}"
        p.surname = None
        return was
    }
    return "had none"
}

fn main() [use] -> None {
    use StdConsole()
    let p = Mut P { name: "Ada", surname: "Lovelace" }
    println(forget(p))
    println(forget(p))
    println("${p.surname ?: "gone"}")
}
//= stdout
//= had Lovelace
//= had none
//= gone

//--- a_narrowed_local_written_in_its_branch_holds_the_write_after_it
// [ir-narrow] A write to a local narrowed from an optional goes to the
// local, not to a copy the narrowing took: inside the branch it reads the
// new value, and after the branch the local holds it. A scalar's binder is
// a copy, so a step or `+=` on it is assigned back to the local.
// Found 2026-11-11: Kotlin assigned the narrowing's `val`, which kotlinc
// refused, and both backends read the value from before the write after
// the branch (and, under a loop, on the next turn).
fn start() [] -> Int? {
    return 12
}

fn main() [use] -> None {
    use StdConsole()
    let o = start()
    if o is Int o_int {
        o_int++
        o = o_int
        println("step in: ${o}")
    }
    println("step after: ${o ?: -1}")
    let p = start()
    if p is Int {
        p = 5
    }
    println("assign after: ${p ?: -1}")
    let q = start()
    if q is Int q_int {
        q_int += 3
        q = q_int
        println("compound in: ${q}")
    }
    println("compound after: ${q ?: -1}")
    let v = start()
    if v is Int v_int {
        let old = v_int++
        let new = ++v_int
        v = v_int
        println("values: ${old} ${new} ${v}")
    }
    println("values after: ${v ?: -1}")
    let l: Long? = 5L
    if l is Long l_long {
        l_long--
        l = l_long
    }
    println("long after: ${l ?: -1L}")
    // An `is` binding is a local of its own: stepping it leaves the
    // subject as it was.
    let b = start()
    if b is Int k {
        k++
        k += 2
        let Some b_some = b
        println("binding: ${k} ${b_some}")
    }
    when b {
        is Int k {
            k = 3
            let Some b_some2 = b
            println("when binding: ${k} ${b_some2}")
        }
        is None {
            println("none")
        }
    }
}
//= stdout
//= step in: 13
//= step after: 13
//= assign after: 5
//= compound in: 15
//= compound after: 15
//= values: 12 14 14
//= values after: 14
//= long after: 4
//= binding: 15 12
//= when binding: 3 12

//--- a_narrowed_local_written_under_a_nested_branch_or_a_loop
// [ir-narrow] The write may sit under an inner `if` or in a loop: a read
// after the inner branch, or a binder on a loop's next turn, reads the
// local again.
fn start() [] -> Int? {
    return 12
}

fn name() [] -> Str? {
    return "a"
}

fn main() [use] -> None {
    use StdConsole()
    let q = start()
    if q is Int q_int {
        if q_int > 0 {
            q = 5
        }
        println("nested: ${q ?: -1}")
    }
    let w = start()
    if w is Int {
        let n = 0
        while n < 3 {
            if w is Int w_now {
                w = w_now + 1
            }
            n++
        }
        println("while: ${w ?: -1}")
    }
    println("while after: ${w ?: -1}")
    let f = start()
    if f is Int {
        for x in List(1, 2, 3) {
            if f is Int f_now {
                f = f_now + x
                f--
            }
        }
        println("for: ${f ?: -1}")
    }
    let s = name()
    if s is Str s_str {
        println("first: ${s_str}")
        s = "bc"
        println("then: ${s}")
    }
    let t = name()
    if t is Str {
        let n = 0
        while n < 2 {
            if t is Str t_now {
                t = "${t_now}x"
            }
            n++
        }
    }
    println("after: ${s ?: "-"} ${t ?: "-"}")
}
//= stdout
//= nested: 5
//= while: 15
//= while after: 15
//= for: 15
//= first: a
//= then: bc
//= after: bc axx

//--- a_narrowed_field_struct_or_when_arm_is_stepped
// [ir-narrow] [rs-narrow-mut] A narrowed field is assigned its stepped
// binder; a struct bound out of an optional is written through (on Rust, a
// `&mut` to the storage's payload); a `when` arm and a wrapper union's arm
// write the subject.
struct Counter canbe Mut {
    n: Int?
}

struct Inner canbe Mut {
    n: Int
}

fn start() [] -> Int? {
    return 12
}

fn either(flag: Bool) [] -> Int | Str {
    if flag {
        return 3
    }
    return "s"
}

fn inner() [] -> Mut Inner? {
    return Mut Inner { n: 1 }
}

fn main() [use] -> None {
    use StdConsole()
    let c = Mut Counter { n: 7 }
    if c.n is Int c_n {
        c.n = c_n + 1
        println("field in: ${c.n ?: -1}")
    }
    println("field after: ${c.n ?: -1}")
    let p = inner()
    if p is Inner p_inner {
        p_inner.n++
        p_inner.n = p_inner.n * 10
        println("struct in: ${p_inner.n}")
    }
    if p is Inner k {
        k.n++
    }
    if p is Inner p_inner2 {
        println("struct after: ${p_inner2.n}")
    }
    let w = start()
    when w {
        is Int w_int {
            w_int++
            w_int += 2
            w = w_int
            println("when in: ${w}")
        }
        is None {
            println("none")
        }
    }
    println("when after: ${w ?: -1}")
    let u = either(true)
    if u is Int u_int {
        u = u_int + 1
    }
    when u {
        is Int u_int2 {
            println("union after: ${u_int2}")
        }
        is Str {
            println("union after: str")
        }
    }
}

type IntOrStr = Int | Str
//= stdout
//= field in: 8
//= field after: 8
//= struct in: 20
//= struct after: 21
//= when in: 15
//= when after: 15
//= union after: 4

//--- a_narrowed_local_read_after_a_step_in_the_same_statement
// [ir-narrow] [op-inc-dec] A read later in the statement that stepped the
// binder, or on the right of a stepping test's `&&`, reads the new value;
// the local is assigned the binder after.
fn start() [] -> Int? {
    return 12
}

fn main() [use] -> None {
    use StdConsole()
    let o = start()
    if o is Int o_int {
        println("${o_int++} ${o_int++}")
        let s = o_int++ + o_int
        println("${s} ${o_int}")
        o = o_int
    }
    let text = "0123456789abcdefghijklmnopqrstuvwxyz"
    let p = start()
    if p is Int p_int {
        while ++p_int is Idx(text) && p_int < 15 {
            println("in: ${p_int}")
        }
        println("after: ${p_int}")
        p = p_int
    }
    println("outside: ${o ?: -1} ${p ?: -1}")
}
//= stdout
//= 12 13
//= 29 15
//= in: 13
//= in: 14
//= after: 15
//= outside: 15 15
