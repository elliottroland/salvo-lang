// A data file: several programs, each with files of its own.
// The text before the first header is a program too.
struct Crate {
    size: Int
}

fn Crate<T>(first: T) -> Crate<T> { return first }

//--- two_files
import std.heap

fn main() {
    let a = Mut List(1)
    //~ error[anything]
    let b = size@core.list(a)
    let c = help()
}
// FILE: helper.sv
import std.json

fn help() {
    let a = List(1)
}
//= stdout
//= Mut List(1)

//--- second
fn main() {
    let x = Set()
}
