// [union-convert] A union does not give its payload to a type that is no union, whichever arm it is
// in: an annotated `let`, a declared return type, a struct field (a literal's or an assigned one), a
// default and an assignment to a local are each refused, the arms sharing a host type or not. The
// value is narrowed to an arm first. What stays: a union of literals is its base everywhere, and a
// one-arm subset is its payload.

//--- refused_at_every_written_target
fn read() [] -> Result<Int, Int> { return Ok(1) }

struct Pair canbe Mut {
    left: Int
    //~ error[type-union:no-whole]
    right: Int = read()
}

fn first() [] -> Int {
    //~ error[type-union:no-whole]
    return read()
}

fn written() [] -> Int {
    //~ error[type-union:no-whole]
    let n: Int = read()
    let c: Int = 0
    //~ error[type-union:no-whole]
    c = read()
    //~ error[type-union:no-whole]
    let p = Mut Pair { left: read() }
    //~ error[type-union:no-whole]
    p.left = read()
    //~ error[type-union:no-whole]
    let j: Int = if n > 0 { read() } else { 0 }
    return n + c + p.left + p.right + j + first()
}

fn an_inferred_local_is_a_written_target() [] -> None {
    let _c = 0
    //~ error[type-union:no-whole]
    _c = read()
}

//--- arms_that_share_a_host_type_are_refused
type Text = Proved NonEmpty Str | Unproved Str

fn label(s: Str) [] -> Text
=> !s {
    if s is NonEmpty { return Proved s }
    return Unproved "-"
}

fn maybe(n: Int) [] -> Result<Int, Int>? {
    if n > 0 { return Ok(n) }
    return None
}

fn shared() [] -> None {
    //~ error[type-union:no-whole]
    let _s: Str = label("a")
    //~ error[type-union:no-whole]
    let _o: Int? = maybe(1)
}

//--- narrowing_to_an_arm_is_the_way
fn read() [] -> Result<Int, Int> { return Ok(1) }

fn narrowed() [] -> Int {
    let r = read()
    if r is Ok r_ok {
        let n: Int = r_ok
        return n
    }
    return 0
}

//--- a_union_of_literals_is_its_base
// [type-literal] Its arms are one arm at run time: no conversion anywhere,
// a call argument included.
fn mode(b: Bool) [] -> "json" | "text" {
    if b { return "json" }
    return "text"
}

fn takes(s: Str) [] -> Int { return 1 }

fn literals() [] -> Int {
    let _s: Str = mode(true)
    //~ type[Str]
    type?(_s)
    return takes(mode(false))
}

//--- a_one_arm_subset_is_its_payload
type Verdict<T> = Good T | Bad T

fn judge(v: Verdict<Int>) [] -> Int {
    return when v {
        is Good v_good { v_good }
        is Bad v_bad { 0 - v_bad }
    }
}

//--- a_join_beside_a_one_arm_subset_is_no_collapse
type Verdict = Good Int | Bad Int
fn read() [] -> Result<Int, Int> { return Ok(1) }

fn judge(v: Verdict) [] -> Int {
    //~ error[type-union:no-whole]
    return when v {
        is Good { v }
        is Bad { read() }
    }
}

//--- an_element_write_is_a_written_target
fn read() [] -> Result<Int, Int> { return Ok(1) }

fn store(xs: Mut Array<Int>) [] -> None {
    //~ error[type-union:no-whole]
    xs[0] = read()
}

//--- a_union_inside_a_type_argument
fn nested(rs: List<Result<Int, Int>>) [] -> None {
    //~ error[var-let-infer:annotation-mismatch]
    let _xs: List<Int> = rs
}
