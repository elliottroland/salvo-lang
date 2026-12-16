// [option-arms] [union-ceiling] A declared union with a `None` arm builds, narrows and matches on
// both backends.
//
// Compile-and-run data ([test-run-data]).

//--- a_none_arm_union_runs_as_its_declaration
type Source = Manual | Imported | None
type Pick = Two | None | Tag Int

fn describe(s: Source) -> Str {
    if s is None {
        return "none"
    }
    return when s {
        is Manual { "manual" }
        is Imported { "imported" }
    }
}

fn pick(p: Pick) -> Str {
    if p is None {
        return "no"
    }
    return when p {
        is Two { "two" }
        is Tag t { "tag ${t}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Source = Manual
    let b: Source = None
    let c: Source = Imported
    println(describe(a))
    println(describe(b))
    println(describe(c))
    println(pick(Two))
    println(pick(None))
    println(pick(Tag 4))
}
//= stdout
//= manual
//= none
//= imported
//= two
//= no
//= tag 4

//--- a_one_arm_none_union_runs_as_its_own_type
struct Circle { r: Int }
type Shape = Circle | None

fn area(s: Shape) -> Int {
    if s is Circle s_circle {
        return s_circle.r * 3
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shape = Circle { r: 2 }
    let b: Shape = None
    println(area(a))
    println(area(b))
}
//= stdout
//= 6
//= 0
