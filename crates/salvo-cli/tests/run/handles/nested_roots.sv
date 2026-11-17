// Results that hold borrows and name their roots on nested positions
// [proj-infer] [proj-anywhere].

//--- a_zip_of_two_lists_reads_both
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(proj(xs) T, proj(ys) U)> {
    let out: Mut List<(proj T, proj U)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let pair: (proj T, proj U) = (x, y)
        add(out, pair)
        i = i + 1
    }
    return out
}

fn keep_long(words: List<Str>, limits: List<Int>) -> Mut List<proj(words) Str> {
    return filter(words, (w) -> size(w) > size(limits))
}

fn main() [use] {
    use StdConsole()
    let names = Mut List("ada", "bo", "cy")
    let ages = List(36, 41)
    for p in zip(names, ages) {
        println("${p.0} ${p.1}")
    }
    let limits = Mut List(1)
    let long = keep_long(names, limits)
    add(limits, 2)
    println(size(long))
    for w in long {
        println(w)
    }
}
//= stdout
//= ada 36
//= bo 41
//= 3
//= ada
//= bo
//= cy
