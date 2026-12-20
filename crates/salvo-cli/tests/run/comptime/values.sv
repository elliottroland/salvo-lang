// a comptime `[when …]` or `[if …]` as a value [comptime-value]: each stamp
// keeps one arm, and the expression is that arm's block [expr-block].

//--- comptime_heads_as_values

struct Inner {
    flag: Bool
}

struct Point {
    x: Int,
    label: Str,
    inner: Inner,
    pair: (Int, Int)
}

fn Int.describe(n: Int) -> Str {
    return "int ${n}"
}

fn Str.describe(s: Str) -> Str {
    return "str ${s}"
}

fn Bool.describe(b: Bool) -> Str {
    return "bool ${b}"
}

comptime fn describe<T is Struct>(v: T) -> Str => v {
    let out = Mut Str("${T.name}(")
    [for field in T.fields] {
        let part = [when field.type.kind] {
            is Struct { "<${describe@[site](v.[field])}>" }
            is Union { "union" }
            is Tuple {
                let n = "tuple"
                n
            }
            is FnType { refuse!("no fns") }
            is Opaque { describe@[site](v.[field]) }
        }
        let sep = [if field.last] { "" } else { ", " }
        out.(string/append)("${field.name}=${part}${sep}")
    }
    out.(string/append)(")")
    return out
}

fn describe(v: Inner) -> Str by describe
fn describe(v: Point) -> Str by describe

// Expanded in place: a value per field name, nested.
comptime fn width(p: Point) -> Int => p {
    let total = 0
    [for field in Point.fields] {
        let w = [when field.name] {
            is "x" {
                let base = p.x
                base * 2
            }
            is "label" { p.label.size() }
            is "inner" { 0 }
            is "pair" {
                [if field.last] {
                    let one = 1
                    one
                } else { 0 }
            }
        }
        total = total + w
    }
    return total
}

fn main() [use] {
    use StdConsole()
    let p = Point { x: 5, label: "abc", inner: Inner { flag: true }, pair: (1, 2) }
    println(describe(p))
    println(describe(Inner { flag: false }))
    println("${width(p)}")
}
//= stdout
//= Point(x=int 5, label=str abc, inner=<Inner(flag=bool true)>, pair=tuple)
//= Inner(flag=bool false)
//= 14
