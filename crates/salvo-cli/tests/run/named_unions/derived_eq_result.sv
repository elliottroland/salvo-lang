// [union-derive] The `std.core.auto` functions on named unions with tags, on both backends:
// two values are equal when they hold the same tag and equal payloads, order by the tag's
// position then the payload, and hash alike when equal. A union with a row is stamped at an
// instance, where its row arm is one arm per member, in the order of the members' names: two
// different members are unequal.

//--- a_union_of_tags
type Shape = Circle Int | Square Int | Gone | Labeled Str : Eq<self> by auto/, Hashed<self> by auto/, Ordered<self> by auto/, ToStr<self> by auto/

fn main() [use] -> None {
    use StdConsole()
    let a: Shape = Circle 1
    let b: Shape = Square 1
    let c: Shape = Gone
    let d: Shape = Labeled "x"
    let e: Shape = Circle 1
    println("${a == b} ${a == e} ${c == c} ${c == a} ${d == d}")
    println("${a < b} ${b < a} ${c < d} ${hash(a) == hash(e)} ${hash(a) == hash(b)}")
    println("${a} ${c} ${d}")
}
//= stdout
//= false true true false true
//= true false true true false
//= 1 Gone x

//--- a_generic_union_of_tags
type Either<T> = Left T | Right Str | Nul : Eq<self> by auto/, Hashed<self> by auto/

fn main() [use] -> None {
    use StdConsole()
    let a: Either<Int> = Left 1
    let b: Either<Int> = Right "1"
    let c: Either<Int> = Left 1
    let d: Either<Int> = Nul
    println("${a == b} ${a == c} ${d == d} ${hash(a) == hash(c)}")
}
//= stdout
//= false true true true

//--- a_result_shaped_union_at_an_instance
struct ParseError : Eq<self> by auto/, Hashed<self> by auto/, Ordered<self> by auto/, ToStr<self> by auto/ { at: Int }
struct HttpError : Eq<self> by auto/, Hashed<self> by auto/, Ordered<self> by auto/, ToStr<self> by auto/ { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn eq(a: Outcome<Int, ParseError | HttpError>, b: Outcome<Int, ParseError | HttpError>) -> Bool by auto/eq
fn hash(value: Outcome<Int, ParseError | HttpError>) -> Long by auto/hash
fn cmp(a: Outcome<Int, ParseError | HttpError>, b: Outcome<Int, ParseError | HttpError>) -> Int by auto/cmp
fn to_str(value: Outcome<Int, ParseError | HttpError>) -> Str by auto/to_str

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError> = Done 1
    let b: Outcome<Int, ParseError | HttpError> = Fail(HttpError { code: 1 })
    let c: Outcome<Int, ParseError | HttpError> = Fail(ParseError { at: 1 })
    let d: Outcome<Int, ParseError | HttpError> = Fail(ParseError { at: 1 })
    let e: Outcome<Int, ParseError | HttpError> = Fail(ParseError { at: 2 })
    println("${a == b} ${a == a} ${b == c} ${c == d} ${c == e}")
    println("${hash(c) == hash(d)} ${hash(b) == hash(c)}")
    println("${cmp(a, b)} ${cmp(b, c)} ${cmp(c, b)} ${cmp(c, d)} ${cmp(c, e)}")
    println("${to_str(a)} ${to_str(c)}")
}
//= stdout
//= false true false true false
//= true false
//= -1 -1 1 0 -1
//= 1 ParseError { at: 1 }
