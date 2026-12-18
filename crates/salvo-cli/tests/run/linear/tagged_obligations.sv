// [tag-claims] [linear-container] A tag application moves what it holds: an obligation put
// under a tag and handed to a consuming parameter is moved there, and the callee ends it.
//
// Compile-and-run data ([test-run-data]).

//--- a_tagged_obligation_moves_into_the_call
linear struct Ticket { id: Int }

type Slot = Held Ticket | Empty

fn spend(t: Ticket) [] -> None => !t {
}

fn close(s: Slot) [] -> Int => !s {
    return when s {
        is Held t {
            let n = t.id
            spend(t)
            n
        }
        is Empty { 0 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let t = Ticket { id: 4 }
    println("${close(Held(t))}")
    println("${close(Empty)}")
}
//= stdout
//= 4
//= 0
