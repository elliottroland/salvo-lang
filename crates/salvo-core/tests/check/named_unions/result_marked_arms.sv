// [result-type] [arm-marked] `marked_arms.sv` over std's `Result<T, ...E> = Ok T ?| Err ...E`
// in place of the test-local `Either<T, E> = Good T ?| Bad E`: the same picks, by the same
// marked arm.

// [arm-marked] [option-arms] `?:`, `?.` and `?>` remove the arms a declaration marks with
// `?|`, which come after the unmarked ones: `Option`'s `None`, the `?| Err` of a
// two-arm union, several marked arms at once. `_` on the right of `?:` is the subset
// of the marked arms; a union with none marked, or a subset of only marked arms, has no pick.

//--- an_option_picks_its_none
fn f(x: Int?) [] -> Int {
    let a = x ?: 0
    //~ type[Int]
    type?(a)
    return a
}

//--- the_kept_arm_of_a_marked_union_is_unwrapped_before_the_join
fn f(e: Result<Int, Str>) [] -> Int {
    let a = e ?: 0
    //~ type[Int]
    type?(a)
    return a
}

fn g(e: Result<Int, Str>) [] -> Int {
    return e ?: 0
}

fn h(e: Result<Int, Str>) [] -> Int {
    let n = e ?: -1
    return n + 1
}

//--- the_right_side_reads_the_marked_arms_as_underscore
fn f(e: Result<Int, Str>) [] -> Int {
    let a = e ?: {
        //~ type[Result.Err Str]
        type?(_)
        0
    }
    return a
}

//--- a_pick_that_leaves_narrows_the_subject_to_the_unmarked_arms
fn f(e: Result<Int, Str>) [] -> Int {
    let n = e ?: return 0
    //~ type[Result.Ok Int]
    type?(e)
    return n
}

//--- a_marked_arm_follows_the_kept_arms
type First = B Str | C Bool ?| A Int
type Middle = A Int | C Bool ?| B Str

fn first(x: First) [] -> Int {
    let _kept = x ?: return 0
    //~ type[First.(B Str | C Bool)]
    type?(x)
    return 1
}

fn middle(x: Middle) [] -> Int {
    let _kept = x ?: return 0
    //~ type[Middle.(A Int | C Bool)]
    type?(x)
    return 1
}

fn placeholder(x: Middle) [] -> Int {
    let _r = x ?: {
        //~ type[Middle.B]
        type?(_)
        return 2
    }
    return 3
}

//--- several_marked_arms_are_removed_together
type Two = A Int ?| B Str ?| C Bool

fn f(x: Two) [] -> Int {
    let _kept = x ?: return 0
    //~ type[Two.A]
    type?(x)
    return 1
}

fn g(x: Two) [] -> Int {
    let _r = x ?: {
        //~ type[Two.(B Str | C Bool)]
        type?(_)
        return 2
    }
    return 3
}

//--- a_union_with_no_marked_arm_has_no_pick
type Plain = P Int | Q Str

fn f(x: Plain) [] -> Int {
    //~ error[arm-marked:none]
    return x ?: 0
}

fn g(x: Plain) [] -> Int {
    //~ error[arm-marked:none]
    let _a = x?.size()
    //~ error[arm-marked:none]
    let _b = x ?> size(_)
    return 0
}

fn size(p: Plain) [] -> Int {
    return 1
}

//--- a_union_with_no_marked_arm_among_the_subjects_arms_has_no_pick
type Wide = A Int | B Str ?| Gone

fn f(x: Wide) [] -> Int {
    if x is A {
        //~ error[arm-marked:none]
        return x ?: 0
    }
    return 1
}

//--- a_subset_of_only_marked_arms_leaves_nothing_to_keep
fn f(e: Result<Int, Str>) [] -> Int {
    if e is Err {
        //~ error[arm-marked:all]
        return e ?: 0
    }
    return 1
}

//--- a_written_set_is_a_union_with_no_marked_arm
type Any3 = Int | Str | Bool

fn f(u: Int | Str | Bool) [] -> Int | Str
=> !u {
    //~ error[arm-marked:none]
    return u ?: "no"
}

//--- a_safe_pipe_replaces_the_unmarked_arms
type Cell = Fine Int ?| Oops Str

fn bump(n: Int) [] -> Cell {
    return Fine n
}

fn f(c: Cell) [] -> Cell
=> !c {
    let r: Cell = c ?> bump(_)
    return r
}

//--- a_safe_nav_applies_the_link_to_the_unmarked_arms
struct Box { n: Int }
type Cell = Fine Box ?| Oops Str

fn step(b: Box) [] -> Cell {
    return Fine(Box { n: b.n + 1 })
}

fn f(c: Cell) [] -> Cell
=> !c {
    let r: Cell = c?.step()
    return r
}

//--- a_pick_with_no_common_ceiling_for_its_result_is_a_join_error
struct Box { n: Int }
type Cell = Fine Box ?| Oops Str

fn f(c: Cell) [] -> Int {
    //~ error[union-join:none]
    let _r = c?.n
    return 0
}

//--- a_marked_union_over_an_optional_payload
// [tag-optional-payload] `Held Int?` is the tag over `Int?`: the union is no optional,
// and `?:` removes `Empty`, keeping the optional payload.
type Slot = Held Int? ?| Empty

fn f(s: Slot) [] -> Int {
    //~ type[Slot]
    type?(s)
    let n = s ?: return 0
    //~ type[Slot.Held (Int?)]
    type?(n)
    let v: Int? = n
    return v ?: 1
}

//--- a_marked_union_over_a_list_payload
type Slot = Held List<Int> ?| Empty

fn f(s: Slot) [] -> Int {
    let _n = s ?: return 0
    //~ type[Slot.Held List<Int>]
    type?(s)
    return 0
}

//--- the_join_of_a_kept_arm_keeps_the_roots_the_values_share
type Held<T> = Got T ?| Nope

fn f(xs: List<Str>, ys: List<Str>, h: Held<Str in xs>) [] -> Int {
    let a = get(ys, 0) ?: return 0
    let _r = h ?: a
    //~ type[Str in (xs | ys)]
    type?(_r)
    return 1
}

//--- a_pick_over_a_union_borrowed_from_a_container_is_refused
fn f(xs: List<Result<Int, Str>>) [] -> Int {
    let total = 0
    for e in xs {
        //~ error[arm-marked:borrowed]
        let n = e ?: 0
        total = total + n
    }
    return total
}

fn g(xs: List<Result<Int, Str>>) [] -> Int {
    let total = 0
    for e in xs {
        let own = copy(e)
        let n = own ?: 0
        total = total + n
    }
    return total
}

//--- two_options_are_two_types_by_their_payloads
fn f(a: Int?, b: Number.Int?) [] -> Int {
    let _x: Number.Int? = a
    let _y: Int? = b
    let _z: Number? = a
    let _w: Number? = b
    return 0
}

//--- the_pick_takes_err_and_the_link_keeps_the_result
struct Inner { nanos: Long }

fn half(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn found() [] -> Result<Inner, Str> {
    return Ok(Inner { nanos: 1L })
}

fn picks(n: Int) [] -> Result<Int, Str> {
    let v = half(n) ?: return _
    //~ type[Result.Ok Int]
    type?(v)
    let w: Int = half(n) ?: 0
    let _nav: Result<Long, Str> = found()?.nanos
    //~ type[Result<Long, Str>]
    type?(_nav)
    return Ok(v + w)
}

//--- the_err_arm_written_first_is_still_the_one_taken
fn first(n: Int) [] -> Err Str | Ok Int {
    return Ok(n)
}

fn picks(n: Int) [] -> Int {
    let v = first(n) ?: 0
    //~ type[Int]
    type?(v)
    return v
}
