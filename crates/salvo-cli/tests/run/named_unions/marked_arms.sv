// [arm-marked] `?:`, `?.` and `?>` remove the arms a declaration marks `?`: the same
// values on both backends whichever position the marked arm has, and one or several
// marked arms.

//--- a_pick_removes_the_marked_arm_wherever_it_stands
type Either<T, E> = Good T | ?Bad E
type First = ?FA Int | FB Long | FC Bool
type Middle = MA Int | ?MB Long | MC Bool
type Two = TA Int | ?TB Long | ?TC Bool

fn either(e: Either<Int, Str>) -> Int {
    return e ?: -1
}

fn first(x: First) -> Str {
    let kept = x ?: return "marked"
    return when kept {
        is FB { "B ${kept}" }
        is FC { "C ${kept}" }
    }
}

fn middle(x: Middle) -> Str {
    let kept = x ?: return "marked"
    return when kept {
        is MA { "A ${kept}" }
        is MC { "C ${kept}" }
    }
}

fn two(x: Two) -> Str {
    let kept = x ?: return "marked"
    return "A ${kept}"
}

fn main() [use] -> None {
    use StdConsole()
    let good: Either<Int, Str> = Good 5
    let bad: Either<Int, Str> = Bad "no"
    println("${either(good)} ${either(bad)}")
    let fa: First = FA 1
    let fb: First = FB 7L
    let fc: First = FC true
    println(first(fa))
    println(first(fb))
    println(first(fc))
    let ma: Middle = MA 2
    let mb: Middle = MB 8L
    let mc: Middle = MC false
    println(middle(ma))
    println(middle(mb))
    println(middle(mc))
    let ta: Two = TA 3
    let tb: Two = TB 9L
    let tc: Two = TC true
    println(two(ta))
    println(two(tb))
    println(two(tc))
}
//= stdout
//= 5 -1
//= marked
//= B 7
//= C true
//= A 2
//= marked
//= C false
//= A 3
//= marked
//= marked

//--- a_safe_nav_and_a_safe_pipe_replace_the_unmarked_arms
struct Box { n: Int }
type Cell = Fine Box | ?Oops Str

fn step(b: Box) -> Cell {
    return Fine(Box { n: b.n + 1 })
}

fn show(c: Cell) -> Str {
    return when c {
        is Fine { "fine ${c.n}" }
        is Oops { "oops ${c}" }
    }
}

fn nav(c: Cell) -> Cell
=> !c {
    return c?.step()
}

fn pipe(c: Cell) -> Cell
=> !c {
    return c ?> step(_)
}

fn main() [use] -> None {
    use StdConsole()
    let fine: Cell = Fine(Box { n: 4 })
    let oops: Cell = Oops "bad"
    println(show(nav(fine)))
    println(show(nav(oops)))
    let fine2: Cell = Fine(Box { n: 7 })
    let oops2: Cell = Oops "worse"
    println(show(pipe(fine2)))
    println(show(pipe(oops2)))
}
//= stdout
//= fine 5
//= oops bad
//= fine 8
//= oops worse

//--- the_kept_arm_is_read_as_its_payload_and_the_marked_arms_as_underscore
type Either<T, E> = Good T | ?Bad E
type Two = TA Int | ?TB Long | ?TC Bool

fn plus_one(e: Either<Int, Str>) -> Int {
    let n = e ?: -1
    return n + 1
}

fn why(e: Either<Int, Str>) -> Str {
    let n = e ?: return describe(_)
    return "ok ${n}"
}

fn describe(b: Either.Bad Str) -> Str {
    return "bad ${b}"
}

fn two(t: Two) -> Str {
    let n = t ?: return mark(_)
    return "a ${n}"
}

fn mark(m: Two.TB Long | TC Bool) -> Str {
    return when m {
        is TB { "b ${m}" }
        is TC { "c ${m}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let g: Either<Int, Str> = Good 5
    let b: Either<Int, Str> = Bad "no"
    println("${plus_one(g)} ${plus_one(b)}")
    println(why(g))
    println(why(b))
    let ta: Two = TA 1
    let tb: Two = TB 2L
    let tc: Two = TC true
    println(two(ta))
    println(two(tb))
    println(two(tc))
}
//= stdout
//= 6 0
//= ok 5
//= bad no
//= a 1
//= b 2
//= c true

//--- a_kept_str_arm_survives_the_pick
// BACKENDS: kotlin
// Rust: the kept arms of a read-only `Str` payload are rebuilt owned (`x.clone()` of a
// `Union3<i32, &str, bool>` into a `Union3<i32, String, bool>`), which rustc refuses:
// the owned and read-only forms of a union are N13a1's.
type Mid = A Int | ?B Str | C Bool

fn mid(x: Mid) -> Str {
    let kept = x ?: return "marked"
    return when kept {
        is A { "A ${kept}" }
        is C { "C ${kept}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Mid = A 2
    let b: Mid = B "b"
    println(mid(a))
    println(mid(b))
}
//= stdout
//= A 2
//= marked
