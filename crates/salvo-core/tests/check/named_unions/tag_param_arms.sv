// [union-tag-param] A bare tag is an arm of a declared union: a generic union's arms take the
// arguments their payload fixes and refuse a tag that leaves one open; a claim beside the tag is the
// claim inside it, so no type has a claim on an arm.

//--- a_tag_that_leaves_an_argument_open_is_refused
type Verdict<T, E> = Good T | Bad E

//~ error[union-subset:open-argument]
fn open(v: Good Int) [] -> Int { return 0 }

//~ error[union-subset:open-argument]
fn open_other(v: Bad Str) [] -> Int { return 0 }

fn full(v: Verdict<Int, Str>.Good Int) [] -> Int { return 0 }

fn written_args(v: Verdict<Int, Str>.Bad Str) [] -> Int { return 0 }

//--- a_tag_of_a_generic_union_that_fixes_every_argument_is_its_arm
type Box<T> = Full T | Empty

fn full(b: Full Int) [] -> Int {
    //~ type[Box<Int>.Full]
    type?(b)
    return 0
}

fn same_as_written(b: Box<Int>.Full Int) [] -> Int { return full(b) }

//--- a_tag_over_a_payload_no_arm_holds_is_refused
type Node = Leaf Int | Branch List<Node>

//~ error[union-set:none]
fn wrong(b: Branch Str) [] -> Int { return 0 }

//--- a_tag_held_by_two_unions_asks_to_qualify
type Left = Pair Int | LeftOther Str
type Right = Pair Int | RightOther Str

//~ error[union-set:ambiguous]
fn both(p: Pair Int) [] -> Int { return 0 }

fn left(p: Left.Pair Int) [] -> Int { return 0 }

//--- a_claim_beside_a_tag_is_the_claim_inside
type Node = Leaf Int | Branch List<Node>

fn before(x: NonEmpty Branch List<Node>) [] -> Int {
    //~ type[Branch NonEmpty List<Node>]
    type?(x)
    return 0
}

fn after(x: Branch NonEmpty List<Node>) [] -> Int {
    //~ type[Branch NonEmpty List<Node>]
    type?(x)
    return 0
}

fn grouped(x: NonEmpty (Branch List<Node>)) [] -> Int {
    type!(x: Branch NonEmpty List<Node>)
    return 0
}

fn spellings_are_one_type(a: NonEmpty Branch List<Node>, b: Branch NonEmpty List<Node>, c: NonEmpty (Branch List<Node>)) [] -> Int {
    return before(b) + after(a) + before(c) + after(c)
}

//--- a_refused_tag_is_reported_wherever_it_is_written
type Node = Leaf Int | Branch List<Node>

//~ error[union-set:none]
struct S { b: Branch Str }

//~ error[union-set:none]
fn ret() -> Branch Str { return "x" }

//~ error[union-set:none]
fn elems(xs: List<Branch Str>) -> Int { return 0 }

//~ error[union-set:none]
fn claimed(x: NonEmpty Branch Str) -> Int { return 0 }

fn annotated() -> Int {
    //~ error[union-set:none]
    let _b: Branch Str = 0
    return 0
}

fn carved(n: Node) -> Int {
    //~ error[union-set:none]
    return f(n) over Branch Str | Leaf Int
}

fn f(n: Node) -> Int { return 0 }

//--- a_bracketed_tag_over_a_payload_its_arm_does_not_hold_is_refused
// `(Held Int)?` is an optional of the tag over `Int`, which no arm of `Slot` holds (its arm is over
// `Int?`).
type Slot = Held Int? | Empty

//~ error[union-set:none]
fn k(v: (Held Int)?) -> Int { return 0 }
