// [rs-free-enum] Two named unions with a free set's arms are neither what the set is spelled as:
// the set keeps its own enum, and its codec names `Count` and `Other` by their declarations.

//--- two_named_unions_with_the_free_sets_arms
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

fn main() [use] -> None {
    use StdConsole()
    let b: Both = count(1)
    let a: Also = other(2)
    println(to_hex(encode(b)))
    println(to_hex(encode(a)))
    println(to_hex(encode(Row { r: Fail(other(3)) })))
}
//= stdout
//= 00000005436f756e7400000001
//= 000000054f7468657200000002
//= 000000044661696c0000000b4f74686572c2a76d61696e00000003
