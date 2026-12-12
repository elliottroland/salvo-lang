// [type-literal] [lit-subset] The type of a set of literals, how it narrows
// and joins; pinned before the set became a subset of a ceiling made for
// its base type.

type Level = "low" | "high"

type Open = "a" | "b" | Other Str

type Bucket = "STANDARD" | "GLACIER"

fn written(x: "a" | "b") [] -> None {
    //~ type["a" | "b"]
    type?(x)
}

fn declared(x: Level, s: Str) [] -> None {
    //~ type[Level]
    type?(x)
    if s is "a" | "b" {
        //~ type["a" | "b"]
        type?(s)
    }
}

fn mid(x: Level | "mid") [] -> Int => x {
    when x {
        is "low" { return 1 }
        is "high" { return 2 }
        is "mid" { return 3 }
    }
}

fn open(x: Open) [] -> Int => x {
    when x {
        is "a" { return 1 }
        is "b" { return 2 }
        is Other { return 3 }
    }
}

fn joined(c: Bool) [] -> None {
    let _j = if c { "low" } else { "high" }
    //~ type[Str]
    type?(_j)
}

fn narrowing(x: Level) [] -> Int {
    if x is "low" {
        //~ type["low"]
        type?(x)
        return 0
    }
    return 1
}

fn takes_wider(x: "low" | "high" | "mid") [] -> Int => x {
    when x {
        is "mid" { return 0 }
        is "low" | "high" { return 1 }
    }
}

fn takes_str(s: Str) [] -> Int => s { return 1 }

// A smaller set fits a wider one, and every set of literals passes as its base.
fn relations(x: Level, y: "low" | "high") [] -> Int => x, y {
    let wider = takes_wider(x) + takes_wider(y) + mid(x) + takes_str(x)
    if x !is "low" {
        //~ type["high"]
        type?(x)
    }
    return wider
}

// A set of literals beside a named union, joined with no type written: the join asks for one, as
// it did when the set was a structural union.
type Count = Num Int

fn join_with_union(c: Bool, l: Level) [] -> None {
    let _j = if c { l } else { Count.Num 1 }
}

// Sets whose literals have two bases relate by their literals too.
fn wide_mixed(x: "a" | "b" | 1) [] -> Int => x {
    when x {
        is "a" | "b" { return 0 }
        is 1 { return 1 }
    }
}

fn narrow_ints(x: 1 | 2) [] -> 1 | 2 | "z" => !x { return x }

fn either(s: "a" | "b", n: 1 | 2, c: Bool) [] -> "a" | "b" | 1 | 2 => !s, !n {
    if c {
        return s
    }
    return n
}

fn mixed_bases(s: "a" | "b", n: 1 | 2, c: Bool) [] -> Int => !s, !n {
    let _picked = either("a", 1, c)
    //~ type["a" | "b" | 1 | 2]
    type?(_picked)
    let _w = narrow_ints(n)
    return wide_mixed(s) + wide_mixed(1)
}
