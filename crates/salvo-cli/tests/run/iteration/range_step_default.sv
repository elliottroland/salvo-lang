// std's `range` has one declaration, `range(start, end, step = 1)`: counting down is written with a negative step.

//--- the_default_step_counts_up_and_a_negative_step_counts_down
fn main() [use] -> None {
    use StdConsole()
    let up = Mut Str()
    for i in range(0, 4) {
        append(up, "${i} ")
    }
    println(up)
    let empty = 0
    for _ in range(5, 0) {
        empty += 1
    }
    println("range(5, 0) runs ${empty} times")
    let down = Mut Str()
    for i in range(5, 0, step = -1) {
        append(down, "${i} ")
    }
    println(down)
    let stepped = Mut Str()
    for i in range(0, 10, 4) {
        append(stepped, "${i} ")
    }
    println(stepped)
}
//= stdout
//= 0 1 2 3 
//= range(5, 0) runs 0 times
//= 5 4 3 2 1 
//= 0 4 8 

//--- the_merged_string_functions_keep_their_callers_names
fn main() [use] -> None {
    use StdConsole()
    let word = Mut Str("ca")
    append_char(word, 't')
    println(word)
    println("${index_of_from("banana", "an", 2) ?: -1}")
    println("${index_of("banana", "an") ?: -1}")
}
//= stdout
//= cat
//= 3
//= 1

//--- the_constructor_sugar_replaces_the_lowercase_constructor_functions
import std.core.deque.Deque
import std.heap.Heap
import std.heap.pop

fn main() [use] -> None {
    use StdConsole()
    let queue = Mut Deque(1, 2, 3)
    add_last(queue, 4)
    println("${queue}")
    let empty: Deque<Int> = Deque()
    println("${size(empty)}")
    let heap = Heap(5, 1, 9)
    println("${pop(heap)}")
}
//= stdout
//= [1, 2, 3, 4]
//= 0
//= 1
