// [col-slice] [place] `Mut.range_step` and `Mut.slice` are namespaced std functions the checker
// treats as locators by their last segment: the runs they answer stay writable.
//
// Compile-and-run data ([test-run-data]).

//--- a_range_step_over_an_array_is_writable

fn main() [use] -> None {
    use StdConsole()
    let a = array_of(1, 2, 3, 4, 5)
    fill(a[0..2], 0)
    println(to_str(a))
}
//= stdout
//= [0, 0, 3, 4, 5]

//--- a_slice_of_a_mut_list_is_writable

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(5, 6, 7)
    fill(Mut.slice(xs, 1, 3), 0)
    fill(slice(xs, 0, 1), 9)
    println(to_str(xs))
}
//= stdout
//= [9, 0, 0]
