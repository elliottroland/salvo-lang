// [union-generic] A union parameter's one bare type variable arm takes
// every argument arm its other arms leave: `eq<T>(a: T?, b: T?)` meets a
// `Json?` with `T = Num | Txt | Nul`, so a pair of optional unions compares
// through `Json`'s own `eq`. Every other arm takes exactly one argument arm:
// one that fits several, binding its variables differently, makes the call
// ambiguous (tags never spread over a union). Two bare variable arms keep
// one arm each.

struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn eq(a: Json, b: Json) [] -> Bool {
    if a is Num a_num && b is Num b_num {
        return a_num.value == b_num.value
    }
    return a is Txt && b is Txt || a is Nul && b is Nul
}

fn hash(j: Json) [] -> Long {
    return when j {
        is Num { 1L }
        is Txt { 2L }
        is Nul { 3L }
    }
}

fn same<T>(a: T, b: T, ?eq: (T, T) -> Bool) [] -> Bool {
    return eq(a, b)
}

fn pairs(j1: Json?, j2: Json?, j3: Json?) [] -> Bool {
    let _s: Mut Set<Json?> = Mut Set()
    return j1 == j2 && eq(j1, j3) && same(j1, j2) && j1 != j3
}

//--- an arm with no eq
// A `T?` binds `T` to every arm but `None`, so the `eq` the operator needs is
// `Json`'s, which this program does not declare.

struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt

fn pairs(j1: Json?, j2: Json?) [] -> Bool {
    //~ error[implicit-fit:no-fill]
    return j1 == j2
}

//--- a bare variable arm is refused
// [union-set] A set whose arm is a type variable has no tag to tell it apart by: a union declares
// the tag (`type Either<T> = Left T | Right Str`).

struct Box<C> { value: C }

//~ error[union-set:untagged-variable]
fn f<T>(x: T | Str) [] -> Int {
    return 0
}

//~ error[union-set:untagged-variable]
fn g<T, C>(x: T | Box<C>) [] -> Int {
    return 0
}

//~ error[union-set:untagged-variable]
//~ error[union-set:untagged-variable]
fn two<T, S>(x: T | S, y: T | S) [] -> Bool {
    return true
}

type Either<T> = Left T | Right Str

fn tagged<T>(x: Either<T>) [] -> Int {
    return 0
}
