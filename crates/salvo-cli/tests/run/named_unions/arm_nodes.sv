// [union-arm-reading] A value of one arm read as its payload, and a payload entering a slot of one
// arm, where the reading meets a generic call, a lent or moved argument and a `for`.
//
// Compile-and-run data ([test-run-data]).

//--- a_generic_call_answering_one_arm_is_read_as_its_payload
type Number = Int | Long

fn keep<T>(x: T) -> T => !x {
    return x
}

fn twice(n: Int) -> Int {
    return n * 2
}

fn pick() -> Number.Int {
    return 21
}

fn main() [use] -> None {
    use StdConsole()
    let p: Number.Int = 4
    let Int kept = keep(p)
    let Int picked = pick()
    println("${twice(kept)} ${twice(picked)}")
}
//= stdout
//= 8 42

//--- a_narrowed_text_is_lent_and_moved_as_its_payload
type Text = Word Str | Count Int

fn width(s: Str) -> Int => s {
    return size(s)
}

fn shout(s: Str) -> Str => !s {
    return "${s}!"
}

fn main() [use] -> None {
    use StdConsole()
    let t: Text = Word "hey"
    if t is Word t_word {
        println("${width(t_word)} ${shout(t_word)}")
    }
}
//= stdout
//= 3 hey!

//--- a_narrowed_list_is_walked_as_its_payload
type Bag = Items List<Int> | Nothing Str

fn total(b: Bag) -> Int {
    let sum = 0
    if b is Items b_items {
        for i in b_items {
            sum += i
        }
    }
    return sum
}

fn main() [use] -> None {
    use StdConsole()
    println("${total(Items(List(1, 2, 3)))} ${total(Nothing "x")}")
}
//= stdout
//= 6 0

//--- a_payload_enters_a_parameter_of_one_arm
type Number = Int | Long

fn shown(n: Number.Int) -> Str {
    let Int n_int = n
    return "${n_int}"
}

fn main() [use] -> None {
    use StdConsole()
    let k = 7
    println("${shown(3)} ${shown(k)}")
}
//= stdout
//= 3 7
