// [loop-do] [rs-do-while] Rust has no `do … while`: a `do` loop is the IR's
// flag loop as it stands, a `loop` whose first pass skips the test.

//--- a_do_loop_is_a_flag_loop
fn count(n: Int) [Console] -> None => n {
    let i = 0
    //~ emits: let mut __first_1: bool = true;
    //~|     loop {
    //~|         if !(__first_1) {
    //~|             if !((i < n)) {
    //~|                 break;
    //~|             };
    //~|         };
    //~|         __first_1 = false;
    //~|         i = i32::wrapping_add(i, 1i32);
    do {
        i = i + 1
        if i == 2 {
            continue
        }
        println(i)
    } while i < n
}
