// [free-widen] A value of a union instance whose row of free-union members is a subset of another
// instance's is rebuilt as that instance (NAMED_UNIONS.md 6.4): the two are different types at run
// time. It is implicit at a return, an annotated `let` and a field, written `::` at a call argument,
// by value only (it consumes an owned source), and refused behind a borrow or a container. Tags are
// `Done` and `Fail` until std's `Result` lands.

//--- a_return_a_let_and_a_field_rebuild_implicitly
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E
struct Holder { r: Outcome<Int, ParseError | HttpError | Timeout> }

fn returned(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Int, ParseError | HttpError | Timeout> => !r {
    return r
}

fn annotated(r: Outcome<Int, ParseError | HttpError>) [] -> None => !r {
    let _w: Outcome<Int, ParseError | HttpError | Timeout> = r
}

fn stored(r: Outcome<Int, ParseError | HttpError>) [] -> Holder => !r {
    return Holder { r: r }
}

fn a_single_member(r: Outcome<Int, ParseError>) [] -> Outcome<Int, ParseError | HttpError> => !r {
    return r
}

//--- a_call_argument_is_widened_by_the_written_rebuild
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn takes(r: Outcome<Int, ParseError | HttpError | Timeout>) [] -> Int => !r { return 1 }

fn plain(r: Outcome<Int, ParseError | HttpError>) [] -> Int => !r {
    //~ error[call-resolve:no-overload]
    return takes(r)
}

fn written(r: Outcome<Int, ParseError | HttpError>) [] -> Int => !r {
    return takes(r ::)
}

fn same_type(r: Outcome<Int, ParseError | HttpError | Timeout>) [] -> Int => !r {
    return takes(r)
}

//--- a_rebuild_is_by_value_only
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E
struct Holder { r: Outcome<Int, ParseError> }
struct Mutable canbe Mut { r: Outcome<Int, ParseError> }

// A field is a place, owned holder or not: a rebuild would leave the holder without it.
fn owned_field(h: Holder) [] -> Outcome<Int, ParseError | HttpError> => !h {
    //~ error[union-convert:borrowed]
    return h.r
}

fn borrowed_field(h: Holder) [] -> Outcome<Int, ParseError | HttpError> {
    //~ error[union-convert:borrowed]
    return h.r
}

fn borrowed_written(h: Holder) [] -> Outcome<Int, ParseError | HttpError> {
    //~ error[union-convert:borrowed]
    return h.r ::
}

fn a_copy(h: Holder) [] -> Outcome<Int, ParseError | HttpError> {
    return copy(h.r) ::
}

//~ error[deduce-default:kept-by-default-moved]
fn kept_parameter(r: Outcome<Int, ParseError>) [] -> Outcome<Int, ParseError | HttpError> {
    return r
}

fn behind_mut(h: Mut Mutable) [] -> Outcome<Int, ParseError | HttpError> {
    //~ error[union-convert:borrowed]
    return h.r ::
}

fn a_rebuilt_local_is_consumed(r: Outcome<Int, ParseError>) [] -> Int => !r {
    let _a: Outcome<Int, ParseError | HttpError> = r
    //~ error[flow-use-after-move:consumed]
    let _b: Outcome<Int, ParseError | HttpError> = r
    return 1
}

//--- a_container_is_not_rebuilt
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn element(xs: List<Outcome<Int, ParseError>>) [] -> List<Outcome<Int, ParseError | HttpError>> => !xs {
    //~ error[fn-syntax:return-mismatch]
    return xs
}

fn element_written(xs: List<Outcome<Int, ParseError>>) [] -> List<Outcome<Int, ParseError | HttpError>> => !xs {
    //~ error[qual-retype:container]
    return xs ::
}

fn takes(xs: List<Outcome<Int, ParseError | HttpError>>) [] -> Int => !xs { return 1 }

fn argument(xs: List<Outcome<Int, ParseError>>) [] -> Int => !xs {
    //~ error[call-resolve:no-overload]
    return takes(xs)
}

//--- a_row_never_shrinks_and_a_non_member_is_no_member
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn shrinks(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Int, ParseError> => !r {
    //~ error[fn-syntax:return-mismatch]
    return r
}

fn other_members(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Int, ParseError | Timeout> => !r {
    //~ error[fn-syntax:return-mismatch]
    return r
}

fn other_value(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Long, ParseError | HttpError | Timeout> => !r {
    //~ error[fn-syntax:return-mismatch]
    return r
}

// `Str` is no member type, so `Str | Timeout` is no row: the widening of `Outcome<Int, Str>`
// into `Outcome<Int, Str | Timeout>` is refused where the second type is written.
//~ error[free-union:member]
fn not_a_member(r: Outcome<Int, Str>) [] -> Outcome<Int, Str | Timeout> => !r {
    return r
}

//--- a_widened_payload_is_rebuilt_inside_its_arm
// The payload of the arm is itself a union that changes: the arm map covers the outer arm and
// the payload's own remap.
type Fault = Slow Int | Gone
struct Late { ms: Int }
struct Early { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn nested(r: Outcome<Int, Fault | Late>) [] -> Outcome<Int, Early | Fault | Late> => !r {
    return r
}

fn nested_written(r: Outcome<Int, Fault | Late>) [] -> Int => !r {
    let _w = wide(r ::)
    return 1
}

fn wide(r: Outcome<Int, Early | Fault | Late>) [] -> Int => !r { return 1 }

//--- a_zero_row_widens_into_a_row
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn none_to_one(r: Outcome<Int>) [] -> Outcome<Int, ParseError> => !r {
    return r
}

fn none_to_many(r: Outcome<Int>) [] -> Outcome<Int, ParseError | HttpError> => !r {
    return r
}

//--- a_row_generic_body_is_not_rebuilt_here
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

//--- an_optional_of_an_instance_is_not_widened
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn optional(r: Outcome<Int, ParseError>?) [] -> Outcome<Int, ParseError | HttpError>? => !r {
    //~ error[fn-syntax:return-mismatch]
    return r
}

fn present(r: Outcome<Int, ParseError>) [] -> Outcome<Int, ParseError | HttpError>? => !r {
    //~ error[fn-syntax:return-mismatch]
    return r
}

fn narrowed_first(r: Outcome<Int, ParseError>?) [] -> Outcome<Int, ParseError | HttpError>? => !r {
    let w = r ?: return None
    let wide: Outcome<Int, ParseError | HttpError> = w
    return wide
}
