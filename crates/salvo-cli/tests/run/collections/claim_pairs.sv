// [qual-refn] [fn-reach] A claim-refined function lives in its claim's namespace beside the
// checked one: `List.get` with `Idx.get`, `List.first` with `NonEmpty.first`. A bare or dot call
// ranks across both; the full name forces one.
//
// Compile-and-run data ([test-run-data]).

//--- list_get_and_idx_get

fn main() [use] -> None {
    use StdConsole()
    let xs = List(10, 20, 30)
    println("${xs.get(1) ?: 0} ${List.get(xs, 5) ?: -1}")
    for i in indices(xs) {
        println(Idx.get(xs, i))
    }
    println(get(xs, 2) ?: 0)
}
//= stdout
//= 20 -1
//= 10
//= 20
//= 30
//= 30

//--- first_and_nonempty_first

fn main() [use] -> None {
    use StdConsole()
    let none: List<Int> = List()
    let some = List(7, 8)
    println("${List.first(none) ?: -1} ${List.first(some) ?: -1} ${NonEmpty.first(some)}")
    println(first(some))
}
//= stdout
//= -1 7 7
//= 7

//--- a_buffer_has_two_receivers_sharing_a_claim_name

fn main() [use] -> None {
    use StdConsole()
    let ib = int_buffer(3, 5)
    let lb = long_buffer(2, 7L)
    println("${ib.get(1) ?: 0} ${lb.get(1) ?: 0L}")
    println("${IntBuffer.get(ib, 9) ?: -1} ${LongBuffer.get(lb, 9) ?: -1L}")
}
//= stdout
//= 5 7
//= -1 -1
