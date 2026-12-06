// [union-collapse] A union collapses into a non-union type written for it:
// an annotated `let`, a declared return type, a struct field (a literal's or
// an assigned one), a default and an assignment to a local, its type written
// or inferred from its first value. The arms may share a host type. A union
// of literals is its base everywhere; a union inside a type argument is not
// converted.

//--- at_every_written_target
fn read() [] -> Ok Int | Err Int { return ok(1) }

struct Pair canbe Mut {
    left: Int
    right: Int = read()
}

fn first() [] -> Int {
    return read()
}

fn written() [] -> Int {
    let n: Int = read()
    //~ type[Int]
    type?(n)
    let c: Int = 0
    c = read()
    //~ type[Int]
    type?(c)
    let p = Mut Pair { left: read() }
    p.left = read()
    let j: Int = if n > 0 { read() } else { 0 }
    return n + c + p.left + p.right + j + first()
}

fn an_inferred_local_collapses_as_a_typed_local() [] -> None {
    // Its type comes from its first value, and holds as a written one does.
    let _c = 0
    _c = read()
    //~ type[Int]
    type?(_c)
}

//--- arms_that_share_a_host_type
type Text = Proved NonEmpty Str | Unproved Str

fn label(s: Str) [] -> Text
=> !s {
    if s is NonEmpty { return Proved s }
    return Unproved "-"
}

fn maybe(n: Int) [] -> Ok Int | Err Int | None {
    if n > 0 { return ok(n) }
    return None
}

fn shared() [] -> None {
    let _s: Str = label("a")
    //~ type[Str]
    type?(_s)
    let _o: Int? = maybe(1)
    //~ type[Int?]
    type?(_o)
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

//--- a_union_inside_a_type_argument
fn nested(rs: List<Ok Int | Err Int>) [] -> None {
    //~ error[var-let-infer:annotation-mismatch]
    let _xs: List<Int> = rs
}
