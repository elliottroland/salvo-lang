// [free-union] A value holding a free union in a row arm is tested by its members' tags
// through the value itself: `r is UnexpectedEnd` narrows to that tag of the one member that
// has it, a tag two members share is qualified with the member, and a `when` may mix member
// heads and member-tag heads, a member covered when all its tags are (the named-unions design record 6.5).
// Tags are `Done` and `Fail` until std's `Result` lands.

//--- a_check_on_a_members_tag_reaches_through_the_member
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Slow Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn which(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    if r is UnexpectedEnd {
        //~ type[ParseError.UnexpectedEnd]
        type?(r)
        return 1
    }
    if r is InvalidValue v {
        //~ type[Str in r]
        type?(v)
        return size(v)
    }
    if r is Slow {
        //~ type[HttpError.Slow Int]
        type?(r)
        return 3
    }
    return 0
}

type Elsewhere = Lost | Found Int

fn not_a_tag_of_any_member(r: Outcome<Int, ParseError | HttpError>) [] -> Bool => r {
    //~ error[is-union:no-arm-matches]
    return r is Lost
}

//--- a_tag_two_members_share_is_qualified
type HttpError = Gone | Timeout
type NetError = Timeout | Reset
type Outcome<T, ...E> = Done T ?| Fail ...E

fn bare(r: Outcome<Int, HttpError | NetError>) [] -> Int => r {
    //~ error[free-union:tag-ambiguous]
    if r is Timeout {
        return 1
    }
    return 0
}

fn in_a_when(r: Outcome<Int, HttpError | NetError>) [] -> Int => r {
    return when r {
        is Done { 1 }
        //~ error[free-union:tag-ambiguous]
        is Timeout { 2 }
        is Fail { 3 }
    }
}

fn qualified(r: Outcome<Int, HttpError | NetError>) [] -> Int => r {
    if r is HttpError.Timeout {
        //~ type[HttpError.Timeout]
        type?(r)
        return 1
    }
    if r is NetError.Timeout {
        //~ type[NetError.Timeout]
        type?(r)
        return 2
    }
    return 0
}

//--- a_when_mixes_member_heads_and_member_tag_heads
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Slow Int
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn by_member(r: Outcome<Int, ParseError | HttpError | Timeout>) [] -> Int => r {
    return when r {
        is Done { 1 }
        is ParseError { 2 }
        is HttpError { 3 }
        is Timeout {
            //~ type[Timeout]
            type?(r)
            r.ms
        }
    }
}

fn by_tag(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    return when r {
        is Done { 1 }
        is UnexpectedEnd { 2 }
        is InvalidValue { 3 }
        is HttpError { 4 }
    }
}

fn the_arm_takes_the_rest(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    return when r {
        is UnexpectedEnd { 1 }
        is Fail { 2 }
        is Done { 3 }
    }
}

fn the_arm_tag_then_a_member(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    return when r {
        is Fail ParseError { 1 }
        is Fail HttpError { 2 }
        is Done { 3 }
    }
}

//--- a_when_over_members_is_exhaustive_over_them
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Slow Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn a_tag_left(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    //~ error[when-exhaustive:missing-arms]
    return when r {
        is Done { 1 }
        is UnexpectedEnd { 2 }
        is HttpError { 3 }
    }
}

fn a_member_twice(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    return when r {
        is Done { 1 }
        is ParseError { 2 }
        //~ error[when-exhaustive:dead-branch]
        is UnexpectedEnd { 3 }
        is HttpError { 4 }
    }
}

//--- a_member_arm_is_a_head_through_a_free_row
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
type AB = A | B

fn show(r: Result<Int, AB | C>) [] -> Int => r {
    return when r {
        is Ok { 0 }
        is A r_a { r_a.n }
        is B r_b { r_b.n }
        is C { r.n }
    }
}

fn missing(r: Result<Int, AB | C>) [] -> Int => r {
    //~ error[when-exhaustive:missing-arms]
    return when r {
        is Ok { 0 }
        is A r_a2 { r_a2.n }
        is C { r.n }
    }
}
