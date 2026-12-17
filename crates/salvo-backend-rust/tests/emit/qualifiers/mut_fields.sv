// [struct-field-canbe-mut] [fn-param-mode] A field written `Mut T` stays
// writable inside a read-only value: a parameter the fn writes into through
// one is lent `&mut`, a parameter only read stays `&`. [rs-mut-field] What
// cannot reach the field mutably is refused: a local bound as a read-only
// borrow, and a binding that would be a copy. [rs-mut-arg-hoist] One place
// lent mutably twice in a call is refused too.

//--- a_parameter_written_into_is_lent_mutably
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }

fn poke(t: Team) -> None {
    //~ emits: pub fn poke(t: &mut crate::main::Team) {
    t.p.hp = 7
}

fn pass_on(t: Team) -> None {
    //~ emits: pub fn pass_on(t: &mut crate::main::Team) {
    //~|     crate::main::poke(&mut *t);
    poke(t)
}

fn read(t: Team) -> Int {
    //~ emits: pub fn read(t: &crate::main::Team) -> i32 {
    return t.p.hp
}

fn each_team(ts: List<Team>) -> None {
    //~ emits: pub fn each_team(ts: &mut Vec<crate::main::Team>) {
    //~|     for mut t in (&mut *ts).iter_mut() {
    for t in ts {
        t.p.hp = 5
    }
}

fn rebound(t: Team) -> None {
    //~ emits: let mut u = &mut *t;
    let u = t
    u.p.hp = 12
}

//--- a_lookup_s_read_only_borrow_is_refused
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }

fn first(ts: List<Team>) -> None {
    let t = get(ts, 0) ?: unreachable!()
    //~ refused[rs-mut-field:shared-borrow]
    t.p.hp = 4
}

//--- an_optional_parameter_s_arm_is_refused
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }

fn opt(o: Team?) -> None {
    if o is Team o_team {
        //~ refused[rs-mut-field:shared-borrow]
        o_team.p.hp = 2
    }
}

//--- a_binding_of_one_of_two_places_is_refused
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }

fn pick(c: Bool, t: Team, s: Team) -> None {
    //~ refused[rs-mut-field:copied-binding]
    let u = if c { t } else { s }
    u.p.hp = 1
}

// A captured binding is not bound as the place: a copy would not see
// `poke`'s write.
fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn seen(t: Team) -> Int {
    //~ refused[rs-mut-field:copied-binding]
    //~ refused[rs-mut-field:borrow-live]
    let v = t
    let h = () -> v.p.hp
    poke(t)
    return h()
}

//--- one_place_lent_mutably_twice_is_refused
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }

fn both(a: Team, b: Team) -> None {
    a.p.hp = 1
    b.p.hp = 2
}

fn heal(xs: List<Mut Player>, ys: List<Mut Player>) -> None {
    for p in xs {
        p.hp = 1
    }
    for p in ys {
        p.hp = 2
    }
}

fn twice(t: Team, xs: List<Mut Player>) -> None {
    //~ refused[proj-independent:shared]
    both(t, t)
    //~ refused[proj-independent:shared]
    heal(xs, xs)
}

//--- a_plain_struct_s_mut_field_is_written_through_a_parameter
// D1's own shape: the struct has no `canbe Mut`, only the field is `Mut`.
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    //~ emits: pub fn poke(t: &mut crate::main::Team) {
    t.p.hp = 7
}

// A loop whose body names the list too walks it by position, as one over
// `Mut` elements does: an `iter_mut()` would hold the list for the loop.
fn each_team(ts: List<Team>) -> None {
    //~ emits: in 0..ts.len() {
    //~ !emits: iter_mut()
    for t in ts {
        t.p.hp = size(ts)
    }
}

//--- a_read_only_borrow_handed_to_a_writer_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn first(ts: List<Team>) -> None {
    let t = get(ts, 0) ?: unreachable!()
    //~ refused[rs-mut-field:shared-borrow]
    poke(t)
}

//--- a_lambda_parameter_handed_to_a_writer_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn each(ts: List<Team>, f: (x: Team) -> None) -> None {
    for t in ts {
        f(t)
    }
}

fn all(ts: List<Team>) -> None {
    //~ refused[rs-mut-field:shared-borrow]
    each(ts, (x) -> poke(x))
}

//--- a_place_named_while_its_mutable_alias_is_live_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn interleaved(t: Team) -> Int {
    //~ refused[rs-mut-field:aliased]
    let u = t
    u.p.hp = 1
    let h = t.p.hp
    u.p.hp = 2
    return h
}

//--- a_place_lent_beside_its_mutable_alias_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn both(a: Team, b: Team) -> None {
    a.p.hp = 1
    b.p.hp = 2
}

fn twice(t: Team) -> None {
    //~ refused[rs-mut-field:aliased]
    let u = t
    both(t, u)
}

//--- a_borrow_live_across_a_write_of_its_place_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn held(t: Team) -> Int {
    //~ refused[rs-mut-field:borrow-live]
    let q = t.p
    poke(t)
    return q.hp
}

//--- a_writer_taken_as_a_read_only_fn_value_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn apply(t: Team, f: (x: Team) -> None) -> None {
    f(t)
}

fn go(t: Team) -> None {
    //~ refused[rs-mut-field:fn-value]
    apply(t, poke)
}

//--- a_kept_closure_handing_a_capture_to_a_writer_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }
struct Job { run: () -> None }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn later(t: Team) -> Job {
    //~ refused[rs-mut-field:kept-closure]
    return Job { run: () -> { poke(t) } }
}

//--- a_borrow_used_in_a_block_s_value_across_a_write_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn arm(c: Bool, t: Team) -> Int {
    let h = if c {
        //~ refused[rs-mut-field:borrow-live]
        let q = t.p
        poke(t)
        q.hp
    } else {
        0
    }
    return h
}

//--- a_lookup_s_borrow_across_a_write_of_its_list_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn each_team(ts: List<Team>) -> None {
    for t in ts {
        t.p.hp = 9
    }
}

fn first(ts: List<Team>) -> Int {
    //~ refused[rs-mut-field:borrow-live]
    let x = get(ts, 0) ?: unreachable!()
    each_team(ts)
    return x.p.hp
}

//--- a_loop_whose_body_writes_its_list_walks_it_by_position
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn each_team(ts: List<Team>) -> None {
    for t in ts {
        t.p.hp = 9
    }
}

fn again(ts: List<Team>) -> Int {
    let n = 0
    //~ emits: in 0..ts.len() {
    //~|         crate::main::each_team(&mut *ts);
    for x in ts {
        each_team(ts)
        n = n + x.p.hp
    }
    return n
}

//--- a_kept_closure_over_a_value_written_in_place_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }
struct Job { run: () -> None }

fn inside() -> Int {
    let t = Team { p: Mut Player { hp: 1 } }
    //~ refused[rs-mut-field:kept-closure]
    let j = Job { run: () -> {
        let u = t
        u.p.hp = 5
    } }
    j.run()
    return t.p.hp
}

//--- a_kept_closure_reading_a_value_written_after_it_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }
struct Job { run: () -> Int }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn outside() -> Int {
    let t = Team { p: Mut Player { hp: 1 } }
    //~ refused[rs-mut-field:kept-closure]
    let j = Job { run: () -> t.p.hp }
    poke(t)
    return j.run()
}

//--- a_closure_keeping_a_borrow_across_a_write_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn later(t: Team) -> Int {
    //~ refused[rs-mut-field:borrow-live]
    let q = t.p
    let h = () -> q.hp
    poke(t)
    return h()
}

//--- a_closure_borrowing_a_capture_across_a_write_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn later(t: Team) -> Int {
    //~ refused[rs-mut-field:borrow-live]
    let h = () -> t.p.hp
    poke(t)
    return h()
}

//--- a_local_assigned_whole_from_a_place_is_refused
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn reset(t: Team) -> None {
    let u = Team { p: Mut Player { hp: 0 } }
    //~ refused[rs-mut-field:copied-binding]
    u = t
    u.p.hp = 5
}

//--- a_binding_of_mut_elements_handed_to_a_writer_is_the_place
// [rs-mut-field] `Mut` elements of a list a value owns are what a `Mut` field
// is: a binding of the parameter handed to a writer re-borrows it, never
// copies it, and the parameter is lent mutably.
struct P canbe Mut { n: Int }

fn inc_all(xs: List<Mut P>) -> None { for p in xs { p.n += 100 } }

//~ emits: pub fn via(v: &mut Vec<crate::main::P>) {
fn via(v: List<Mut P>) -> None {
    //~ emits: let mut w = &mut *v;
    let w = v
    inc_all(w)
}

//--- a_binding_of_mut_elements_it_cannot_be_the_place_of_is_refused
// [rs-mut-field] Where the binding cannot be the place (one of two places, a
// capture, a whole assignment), a copy would miss the writes: refused.
struct P canbe Mut { n: Int }

fn inc_all(xs: List<Mut P>) -> None { for p in xs { p.n += 100 } }

fn pick(c: Bool, a: List<Mut P>, b: List<Mut P>) -> None {
    //~ refused[rs-mut-field:copied-binding]
    let u = if c { a } else { b }
    inc_all(u)
}

fn reset(v: List<Mut P>) -> None {
    let r = Mut List<Mut P>()
    //~ refused[rs-mut-field:copied-binding]
    r = v
    inc_all(r)
}

fn captured(v: List<Mut P>) -> None {
    //~ refused[rs-mut-field:copied-binding]
    let c = v
    let f = () -> inc_all(c)
    f()
}
