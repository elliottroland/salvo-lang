// [ir-union-tables] [union-generic] A generic union whose arm is another generic union over
// the same parameter: the declaration's payloads name the inner union over the declaration's
// own parameter, and both backends declare the outer union from them.

//--- an_arm_naming_a_generic_union_over_the_same_parameter
type Wrap<T> = Full T | Hollow Str
type Box<T> = Has Wrap<T> | Empty Int

fn show(b: Box<Int>) -> Str {
    return when b {
        is Has { "has" }
        is Empty { "empty" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let w: Wrap<Int> = Wrap.Full 1
    let b: Box<Int> = Box.Has w
    println(show(b))
    println(show(Box.Empty 2))
}
//= stdout
//= has
//= empty
