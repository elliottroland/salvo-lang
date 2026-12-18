// A data file: several programs, each with files of its own.

//--- two_files
import std/heap

fn main() {
    let a = List.mut(1)
    //~ error[anything]
    let b = core/list/size(a)
    let c = help()
}
// FILE: helper.sv
import std/json

fn help() {
    let a = List.new(1)
}
//= stdout
//= Mut List(1)

//--- second
fn main() {
    let x = Set.empty()
}
