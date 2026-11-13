// [loop-do] [ast-print] A `do` loop prints as written: its braces with the
// `while` after the `}`, or its terminal `...` with the `while` on the head's
// line and the rest of the block after it. A one-line body breaks as any
// body does.

fn counts(n: Int) -> Int {
    let i = 0
    do {
        i++
    } while i < n
    do {
        // a comment in the body
        i--
        if i == 2 {
            continue
        }
    } while (i > 0) && i != n
    do {
        let j = 0
        do {
            j++
        } while j < i
    } while ++i is Idx(xs)
    return i
}

fn terminal(n: Int) -> None {
    let k = n
    do ... while k > 0
    print(k)
    k--
}
