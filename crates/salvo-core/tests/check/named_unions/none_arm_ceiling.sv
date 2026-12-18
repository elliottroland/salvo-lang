// [option-arms] [union-ceiling] A declaration with a `None` arm beside two or more others is the
// optional of the ceiling of the others, and reads by its name.

//--- a_none_arm_declaration_reads_by_its_name
type Source = Manual | Imported | None

fn take(s: Source) [] -> Int {
    //~ type[Source]
    type?(s)
    return 1
}

fn is_none(s: Source) [] -> Int {
    if s is None {
        return 0
    }
    //~ type[Option.Some Source]
    type?(s)
    return 1
}

fn by_arm(s: Source) [] -> Int {
    if s is Manual {
        //~ type[Option.Some Source.Manual]
        type?(s)
        return 2
    }
    return 3
}

//--- a_none_arm_in_the_middle_keeps_its_arm_names
type Pick = Two | None | Tag Int

fn by_tag(p: Pick) [] -> Int {
    if p is Tag {
        //~ type[Option.Some Pick.Tag Int]
        type?(p)
        return 1
    }
    return 0
}

//--- one_other_arm_is_its_own_type
type Shape = Circle | None

fn one(s: Shape) [] -> Int {
    //~ type[Shape]
    type?(s)
    return 1
}

fn narrow(s: Shape) [] -> Int {
    if s is Circle {
        //~ type[Option.Some Shape]
        type?(s)
        return 2
    }
    return 0
}

//--- an_arm_after_none_is_written_as_a_type
type Pick = Two | None | Tag Int | Three

fn tagged(p: Pick.Tag Int) [] -> Int {
    //~ type[Pick.Tag Int]
    type?(p)
    return 1
}

fn pair(p: Pick.(Two | Three)) [] -> Int {
    //~ type[Pick.(Two | Three)]
    type?(p)
    return 2
}

fn whole(p: Pick) [] -> Int {
    if p is Tag p_tag {
        return tagged(p_tag)
    }
    return 0
}

//--- a_generic_declaration_with_a_none_arm
type Slot<T> = Full T | Spare Str | Lost Int | None

fn slot(s: Slot<Int>) [] -> Int {
    //~ type[Slot<Int>]
    type?(s)
    return 1
}

//--- none_first
type Lead = None | Left Int | Right Str

fn lead(l: Lead) [] -> Int {
    //~ type[Lead]
    type?(l)
    if l is Right {
        //~ type[Option.Some Lead.Right Str]
        type?(l)
        return 1
    }
    return 0
}

//--- a_named_union_arm_beside_none_stays_one_arm
struct A { n: Int }
struct B { s: Str }
type AB = A | B
type Held = AB | Str | None

fn held(h: Held) [] -> Int {
    //~ type[Held]
    type?(h)
    if h is AB {
        return 1
    }
    if h is Str {
        return 2
    }
    return 0
}
