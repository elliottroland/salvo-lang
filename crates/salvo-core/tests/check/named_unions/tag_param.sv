// [union-tag-param] A tag with its payload written bare as a type, where one declared union in scope has the arm, is that
// union's one-arm subset, as `Json.Object` is: a recursive payload (the union's own name inside it) reads as the declared arm.

type Node = Leaf Int | Branch List<Node> | Table Map<Str, Node> | Text Str

fn branch_size(b: Branch List<Node>) -> Int {
    //~ error[union-arm-reading:payload-read]
    return b.size()
}

fn table_size(t: Table Map<Str, Node>) -> Int {
    //~ error[union-arm-reading:payload-read]
    return t.size()
}

fn leaf_value(l: Leaf Int) -> Int {
    //~ error[union-arm-reading:payload-read]
    return l + 1
}

fn node_size(n: Node) -> Int {
    return when n {
        is Leaf { n.leaf_value() }
        is Branch { n.branch_size() }
        is Table { n.table_size() }
        is Text { 0 }
    }
}

fn arm_is_a_node(b: Branch List<Node>) -> Int {
    return node_size(b)
}

fn arm_spelled_with_union(b: Node.Branch) -> Int {
    return b.branch_size()
}

type Num = Int | Long

type Value = Count Num | Words List<Str>

fn narrowed_payload(n: Count Int) -> Int {
    //~ type[Value.Count Num.Int]
    type?(n)
    return 0
}

fn same_as_narrowed_payload(n: Value.Count Int) -> Int {
    return narrowed_payload(n)
}

fn arm_spelled_with_union_and_payload(b: Node.Branch List<Node>) -> Int {
    return b.branch_size()
}

fn both_spellings(a: Branch List<Node>, b: Node.Branch, c: Node.Branch List<Node>) -> Int {
    //~ type[Node.Branch]
    type?(a)
    //~ type[Node.Branch]
    type?(b)
    //~ type[Node.Branch]
    type?(c)
    return 0
}

// A tag exists only as an arm of a declared union: over a payload its arm does not hold it is refused, over a
// generic union's arm it is that arm with the arguments its payload fixes, and in two unions it asks to be qualified.
type Box<T> = Full T | Empty

type Left = Pair Int | LeftOther Str

type Right = Pair Int | RightOther Str

//~ error[union-set:none]
fn other_payload(b: Branch Str) -> Int { return 0 }

fn generic_arm(f: Full Int) -> Int {
    //~ type[Box<Int>.Full]
    type?(f)
    return 0
}

//~ error[union-set:ambiguous]
fn two_unions(p: Pair Int) -> Int { return 0 }

fn claim_inside_the_tag(claimed: NonEmpty Branch List<Node>) -> Int {
    //~ type[Branch NonEmpty List<Node>]
    type?(claimed)
    return 0
}

fn narrowed_to_a_claimed_tag(n: Node) -> Int {
    if n is Branch {
        //~ error[call-resolve:no-overload]
        return claimed_branch(n)
    }
    return 0
}

fn claimed_branch(b: NonEmpty Branch List<Node>) -> Int {
    //~ error[union-arm-reading:payload-read]
    return b.size()
}

// A one-arm union naming its tag as itself keeps the tag over a payload: the member a free union holds.
type Code = Code Str

fn own_named(c: Code Str) -> Int {
    //~ type[Code Str]
    type?(c)
    return 0
}
