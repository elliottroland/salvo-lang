// [rs-free-enum] A free union's member set is a Rust enum of its own, in the shared
// `free_unions` module: a variant per member, named by the member; a set two modules use is
// one enum; widening between sets rebuilds the value by member.

//--- a_member_set_is_one_enum_across_modules
import lib.make
import lib.A
import lib.C

struct B { b: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ emits(free_unions.rs): pub enum Free_A_C_6cd877a9 {
//~ emits(free_unions.rs):     A(crate::lib::A),
//~ emits(free_unions.rs):     C(crate::lib::C),
//~ emits(free_unions.rs): pub enum Free_A_B_C_cc0aaf27 {
//~ emits(free_unions.rs):     B(crate::B),
//~ !emits(free_unions.rs): Union
//~ emits(main.rs): crate::free_unions::Free_A_C_6cd877a9::A(__v_) => crate::free_unions::Free_A_B_C_cc0aaf27::A(__v_)
//~ emits(main.rs): crate::free_unions::Free_A_C_6cd877a9::C(__v_) => crate::free_unions::Free_A_B_C_cc0aaf27::C(__v_)
fn widen(r: Outcome<Int, A | C>) -> Outcome<Int, A | C | B> => !r {
    return r
}

//~ emits(lib.rs): pub fn make(mut n: i32) -> crate::lib::Outcome<i32, crate::free_unions::Free_A_C_6cd877a9> {
fn main() [] -> None {
    let x: Outcome<Int, A | C> = make(1)
    let _y = widen(x)
}
// FILE: lib.sv
export struct A { a: Int }
export struct C { c: Int }
export type Outcome<T, ...E> = Done T | ?Fail ...E

export fn make(n: Int) -> Outcome<Int, A | C> {
    return Done n
}
