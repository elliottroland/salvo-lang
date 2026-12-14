// [union-narrow-view] A name narrowed to one arm of a named union is a view of the arm's payload
// in the variable, `P in x`, which ranks as `P`; an arm written as a type (`Json.Str`) is the
// union's, whose functions rank first. A narrowing to several arms stays a subset and a unit arm
// stays the arm.

//--- each_narrowing_form_gives_a_view
struct P canbe Mut { x: Int }
type U = Pt Mut P | Num Int | Empty

fn half(n: Int) [] -> Result<Int, Str> {
    return Ok(n / 2)
}

fn forms(u: U, r: Result<Int, Str>) [] -> Int => u, r {
    if u is Num {
        //~ type[Int in u]
        type?(u)
    }
    when u {
        is Pt {
            //~ type[Mut P in u]
            type?(u)
        }
        is Num { }
        is Empty {
            // A unit arm stays the arm.
            //~ type[U.Empty]
            type?(u)
        }
    }
    if u is Pt | Num {
        // Several arms stay a subset.
        //~ type[U.(Pt Mut P | Num Int)]
        type?(u)
    }
    if r !is Ok {
        //~ type[Str in r]
        type?(r)
        return 0
    }
    // Past an exit.
    //~ type[Int in r]
    type?(r)
    let k = half(4) ?: return 0
    // The kept side of a pick over a temporary owns its scalar payload.
    //~ type[Int]
    type?(k)
    return k
}

//--- let_keeps_a_view_or_copies_a_scalar
struct Box { items: List<Str> }
type V = Many Box | One Int

fn get(v: V) [] -> V => !v { return v }

fn lets(w: V) [] -> Int => !w {
    let v = get(w)
    when v {
        is Many {
            let b = v
            //~ type[Box in v]
            type?(b)
            return b.items.size()
        }
        is One {
            let n = v
            //~ type[Int]
            type?(n)
            return n
        }
    }
}

fn stale(w: V) [] -> Int => !w {
    let v = get(w)
    if v is Many {
        let b = v
        v = One 1
        //~ error[fate-poison:shared-root]
        return b.items.size()
    }
    return 0
}

//--- moving_a_view_moves_the_payload_out_of_an_owned_root
struct Box { items: List<Str> }
type V = Many Box | One Int

fn keep(b: Box) [] -> Box => !b { return b }
fn get() [] -> V { return Many Box { items: List("a") } }

fn owned() [] -> Int {
    let v = get()
    if v is Many {
        let k = keep(v)
        //~ error[flow-use-after-move:consumed]
        let _n = v.items.size()
        return k.items.size()
    }
    return 0
}

// A view of a borrowed root stays unmovable.
//~ error[deduce-default:promised-back-moved]
fn borrowed(v: V) [] -> Int => v {
    if v is Many {
        let k = keep(v)
        return k.items.size()
    }
    return 0
}

//--- a_written_arm_re_types_the_view_back
type Number2 = Int | Long

fn f(x: Int) [] -> Str { return "int" }
fn f(x: Number2) [] -> Int { return 2 }

fn back(w: Number2) [] -> Int {
    let o = w
    if o is Int {
        let _p: Str = f(o)
        let a: Int = f(o :: Number2.Int)
        let _z = o :: Number2.Int
        //~ type[Number2.Int]
        type?(_z)
        o ::= Number2.Int
        //~ type[Number2.Int]
        type?(o)
        let n: Int = f(o)
        // A fresh narrowing makes it a view again.
        if o is Int {
            //~ type[Int in o]
            type?(o)
            let _q: Str = f(o)
        }
        return a + n
    }
    return 0
}

//--- ranking_a_written_arm_and_a_narrowed_name
type Json = Object Map<Str, Json> | Str | Null : ToStr<self> {
    fn to_str(json: Json) -> Str {
        return when json {
            is Object { "object" }
            // The view of the `Str` payload: `to_str(Str)`, not this function again.
            is Str { "\"${json}\"" }
            is Null { "null" }
        }
    }
}

fn shown(s: Str) [] -> Int { return 1 }
fn shown(j: Json) [] -> Str { return "json" }

// A function on the arm is a `Json` function.
fn size_of(json: Json.Object) [] -> Int { return json.size() }

fn next_str(text: Str) [] -> Json.Str {
    return Json.Str text.copy()
}

fn calls(j: Json) [] -> Int => j {
    // A written arm (`Json.Str`) ranks as the union.
    let _whole: Str = shown(next_str("a"))
    if j is Str {
        // A narrowed name ranks as its payload.
        return shown(j)
    }
    if j is Object {
        return size_of(j)
    }
    return 0
}

//--- a_name_no_payload_candidate_takes_is_passed_whole
type Number2 = Int | Long

fn g(x: Number2) [] -> Int { return 1 }
fn f(x: Int) [] -> Str { return "int" }
fn f(x: Number2) [] -> Int { return 2 }

fn calls(w: Number2) [] -> Int {
    let o = w
    if o is Int {
        let _payload: Str = f(o)
        return g(o)
    }
    return 0
}

//--- a_union_takes_no_mut
type Json = Str | Number2 | Null
type Number2 = Int | Long

//~ error[union-claim:mut-on-union]
fn grow(x: Mut Json) [] -> None { }

//--- a_recursive_arm_passes_its_payload_and_the_written_arm_the_value
type Expr = Lit Int | Neg Expr

fn eval(e: Expr) [] -> Int => e {
    if e is Neg {
        //~ type[Expr in e]
        type?(e)
        return 0 - eval(e) + eval(e :: Expr.Neg)
    }
    return 1
}

//--- a_view_captured_by_a_lambda_and_one_reassigned_in_a_loop
struct P canbe Mut { x: Int }
type U = Pt Mut P | Num Int

fn captured(u: U) [] -> Int => u {
    if u is Pt {
        let f = () -> u.x
        return f()
    }
    return 0
}

fn looped() [] -> Int {
    let u: U = Num 3
    if u is Num {
        for i in List(1, 2) {
            u = Num i
        }
        //~ type[U]
        type?(u)
    }
    return 0
}

//--- two_arguments_preferring_different_candidates_are_ambiguous
type Number2 = Int | Long

fn f(a: Int, b: Number2) [] -> Int { return 1 }
fn f(a: Number2, b: Int) [] -> Int { return 2 }

fn calls(v: Number2, w: Number2) [] -> Int {
    let o = v
    let p = w
    if o is Int && p is Int {
        //~ error[fn-overload-ambiguous:call]
        return f(o, p)
    }
    return 0
}

//--- a_generic_candidate_does_not_settle_a_concrete_ambiguity
type N = Int | Long

fn f<T>(a: T, b: Int) [] -> Int { return 1 }
fn f(a: Int, b: N) [] -> Str { return "s" }

fn calls(v: N, w: N) [] -> Int {
    let o = v
    let p = w
    if o is Int && p is Int {
        //~ error[fn-overload-ambiguous:call]
        let _r = f(o, p)
    }
    return 0
}

//--- a_view_is_the_direct_read_of_the_narrowed_name
struct Box { items: List<Str> }
type V = Many Box | One Int

fn in_a_list(w: V) [] -> Int => !w {
    let o = w
    if o is Many {
        let xs = List(o)
        //~ type[NonEmpty List<V.Many Box>]
        type?(xs)
        return xs.size()
    }
    return 0
}

fn in_a_tuple(w: V) [] -> Int => !w {
    let o = w
    if o is Many {
        let t = (o, 1)
        let (a, _n) = t
        //~ type[V.Many Box]
        type?(a)
        return a.items.size()
    }
    return 0
}

fn from_a_lambda(w: V) [] -> Int => !w {
    let o = w
    if o is Many {
        let f = () -> o
        //~ type[() -> V.Many Box]
        type?(f)
        let g = f()
        //~ type[V.Many Box]
        type?(g)
        return g.items.size()
    }
    return 0
}

type W = Wrap V.Many | Other Int

fn id<T>(x: T) [] -> T => !x { return x }

fn tagged_or_piped(w: V, b: Bool) [] -> Int => !w {
    let o = w
    if o is Many {
        if b {
            let _t = Wrap o
            //~ type[Wrap (V.Many Box)]
            type?(_t)
            return 0
        }
        let p = o |> id(_)
        //~ type[V.Many Box]
        type?(p)
        return p.items.size()
    }
    return 0
}

fn direct(w: V) [] -> Int => !w {
    let o = w
    if o is Many {
        let b = o
        //~ type[Box in o]
        type?(b)
        return b.items.size()
    }
    return 0
}

fn borrowed(v: V) [] -> Int => v {
    if v is Many {
        // A borrowed root shows no projection qualifier.
        //~ type[Box in v]
        type?(v)
    }
    return 0
}

fn mk() [] -> Result<Box, Str> { return Ok Box { items: List("a") } }

fn picked() [] -> Int {
    let r = mk()
    let b = r ?: return 0
    r = Err "x"
    //~ error[fate-poison:shared-root]
    return b.items.size()
}

//--- a_written_arm_stays_written_until_a_type_test_of_the_arm
type Number2 = Int | Long

fn back(w: Number2, b: Bool) [] -> Int {
    let o = w
    if o is Int {
        o ::= Number2.Int
        if b {
            //~ type[Number2.Int]
            type?(o)
        }
        for _i in List(1) {
            //~ type[Number2.Int]
            type?(o)
        }
        if b && o is Int {
            //~ type[Int in o]
            type?(o)
        }
        //~ type[Number2.Int]
        type?(o)
    }
    return 0
}

//--- a_second_test_of_the_arm_held_keeps_the_view
struct Box { items: List<Str> }
type V = Many Box | One Int

fn mk() [] -> V { return One 1 }

fn second() [] -> Int {
    let v = mk()
    if v is Many {
        return 0
    }
    if v is One {
        //~ type[Int in v]
        type?(v)
        return v
    }
    return 0
}

//--- an_implicit_ranks_a_written_arm_as_a_call_does
// A written arm type with a generic payload: the union's function outranks the payload's generic
// one and the lift into an optional, at a call and at an implicit alike.
type J = Num Int | Obj Map<Str, J> {
    fn eq(a: J, b: J) -> Bool { return true }
    fn to_str(j: J) -> Str { return "J" }
}

fn obj() [] -> J.Obj { return Obj Map("a": Num 1) }

fn same<T>(a: T, b: T, ?eq: (T, T) -> Bool) [] -> Bool { return eq(a, b) }
fn show<T>(a: T, ?to_str: (T) -> Str) [] -> Str { return to_str(a) }

fn written() [] -> Bool {
    let x = obj()
    let direct = eq(x, obj())
    let called = to_str(x)
    return same(x, obj()) && direct && show(x) == called
}

//--- an_implicit_ranks_a_narrowed_view_as_a_call_does
type J = Num Int | Obj Map<Str, J> {
    fn to_str(j: J) -> Str { return "J" }
}

fn show<T>(a: T, ?to_str: (T) -> Str) [] -> Str { return to_str(a) }

fn narrowed(j: J) [] -> Str {
    if j is Obj {
        //~ type[Map<Str, J> in j]
        type?(j)
        return show(j)
    }
    return ""
}
