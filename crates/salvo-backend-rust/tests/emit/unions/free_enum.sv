// [rs-free-enum] A free union's member set is a Rust enum of its own, in the shared
// `free_unions` module: a variant per member, named by the member; a set two modules use is
// one enum; widening between sets rebuilds the value by member.

//--- a_member_set_is_one_enum_across_modules
import lib/make
import lib/A
import lib/C

struct B { b: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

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
export type Outcome<T, ...E> = Done T ?| Fail ...E

export fn make(n: Int) -> Outcome<Int, A | C> {
    return Done n
}

//--- a_one_arm_member_is_named_by_its_declaration_on_the_wire
// [rs-wire] [union-wire] A member that is a whole union of one arm is its payload in the enum's
// variant, and its wire name is its declaration's, never the payload's it shares with another.
import std/codec/

type Count = Num Int
type Other = Num Int
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Row { r: Outcome<Int, Count | Other> }

fn other(n: Int) -> Other {
    return Other.Num n
}

//~ emits(free_unions.rs):     Count(i32),
//~ emits(free_unions.rs):     Other(i32),
//~ emits(free_unions.rs): crate::wire::__enc_name_(&"Count§main".to_string(), out);
//~ emits(free_unions.rs): crate::wire::__enc_name_(&"Other§main".to_string(), out);
//~ !emits(free_unions.rs): <i32 as crate::wire::__Wire_>::__name_()
fn main() [use] -> None {
    use StdConsole()
    println(to_hex(encode(Row { r: Fail(other(3)) })))
}

//--- two_named_unions_with_the_free_sets_arms_leave_it_its_own_enum
// [rs-wire] Two named unions with the free set's arms are neither what the set is spelled as: it is its
// own enum, whose codec names `Count` and `Other` by their declarations, not by their payload `Int`.
import std/codec/

type Count = Num Int
type Other = Num Int
type Both = Count | Other
type Also = Count | Other
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Row { r: Outcome<Int, Count | Other> }

fn count(n: Int) -> Count {
    return Count.Num n
}
fn other(n: Int) -> Other {
    return Other.Num n
}

//~ emits(free_unions.rs):     Count(i32),
//~ emits(free_unions.rs):     Other(i32),
//~ emits(free_unions.rs): crate::wire::__enc_name_(&"Count§main".to_string(), out);
//~ !emits: crate::unions::
fn main() [use] -> None {
    use StdConsole()
    let b: Both = count(1)
    let a: Also = other(2)
    println(to_hex(encode(b)))
    println(to_hex(encode(a)))
    println(to_hex(encode(Row { r: Fail(other(3)) })))
}
