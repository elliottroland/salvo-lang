// [type-union-spread] A union parameter's one bare type variable arm takes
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
    if a is Num && b is Num {
        return a.value == b.value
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

//--- the bare variable takes the rest
// `T | Str` at `A | B | Str` binds `T = A | B`: the call resolves whole, to
// the generic, where before it was dispatched over the arms.

struct A {}
struct B {}
struct Box<C> { value: C }

fn f<T>(x: T | Str) [] -> Int {
    return 0
}

fn f(x: A) [] -> Str {
    return "A"
}

fn f(x: B) [] -> Str {
    return "B"
}

fn g<T, C>(x: T | Box<C>) [] -> C? {
    return None
}

fn r<T, S>(x: Ok T | Err S) [] -> T? {
    return None
}

fn h(x: Str | Int) [] -> Int {
    return 1
}

fn h(x: Bool) [] -> Int {
    return 2
}

fn two<T, S>(x: T | S, y: T | S) [] -> Bool {
    return true
}

fn calls(u: A | B | Str, w: Str | Int | Box<A>, v: Str | Box<A> | Box<B>, o: Ok A | Ok B | Err Str, t: A | B | Str, n: NonEmpty Str | Str | Int, z: NonEmpty Str | Str | Bool) [] -> None {
    let _a = f(u)
    //~ type[Int]
    type?(_a)
    let _b = g(w)
    //~ type[A?]
    type?(_b)
    //~ error[type-union-spread:ambiguous]
    let _c = g(v)
    //~ error[type-union-spread:ambiguous]
    let _d = r(o)
    // A concrete arm takes one argument arm too: `Str` fits two here.
    //~ error[type-union-spread:ambiguous]
    let _m = f(n)
    // With no variable to bind nothing is ambiguous: carved with `over`.
    let _p = h(z) over *
    // Written type arguments settle each.
    let _e = g<Str | Box<B>, A>(v)
    //~ type[A?]
    type?(_e)
    let _h = r<A | B, Str>(o ::)
    //~ type[(A | B)?]
    type?(_h)
    // Two bare variable arms take one arm each: three arms do not fit. Two
    // operands, since one is dispatched over its arms (`two(t)` over one
    // operand resolves arm by arm).
    //~ error[call-resolve:no-overload]
    let _k = two(t, t)
}

type AnyABStr = A | B | Str
type AnyStrIntBox = Str | Int | Box<A>
type StrOrBox = Str | Box<B>
