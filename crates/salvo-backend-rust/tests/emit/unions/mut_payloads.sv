// [rs-union-enum] A union with `Mut` arms is lent as its lent enum, one
// variant per tag holding the arm's borrow; an arm that is such a union is
// lent as that union's lent enum. A root-generic union is an enum generic
// over its arms. What the programs do is run data
// (`salvo-cli/tests/run/named_unions/mut_union.sv`, `unwrap_mut.sv`).

//--- a_mut_armed_union_is_lent_as_its_lent_enum
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
type Ab = Mut A | Mut B

//~ emits: pub enum Ab__Lent<T1, T2> {
//~ emits: pub fn poke(mut u: crate::Ab__Lent<&mut crate::A, &mut crate::B>) {
fn poke(u: Ab) -> None {
    //~ emits: let mut u__1_ = match &mut u { crate::Ab__Lent::A(__v_) => &mut **__v_, _ => unreachable!() };
    if u is A { add(u.xs, 9) }
}

fn main() -> None {
    let a = Mut A { xs: Mut List(1) }
    //~ emits: crate::poke(crate::Ab__Lent::A(&mut a));
    poke(a)
}

//--- a_nested_mut_armed_arm_is_its_own_lent_enum
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
type Ab = Mut A | Mut B
struct Q canbe Mut { ns: Mut List<Int> }
type Wide = W Ab | Other Mut Q

//~ emits: pub fn poke(mut w: crate::Wide__Lent<crate::Ab__Lent<&mut crate::A, &mut crate::B>, &mut crate::Q>) {
fn poke(w: Wide) -> None {
    //~ emits: let mut ab = match &mut w { crate::Wide__Lent::W(__w_) => match __w_ { crate::Ab__Lent::A(__u_) => crate::Ab__Lent::A(&mut **__u_), crate::Ab__Lent::B(__u_) => crate::Ab__Lent::B(&mut **__u_) }, _ => unreachable!() };
    if w is W ab {
        if ab is A { add(ab.xs, 9) }
    }
}

fn main() -> None {
    let a = Mut A { xs: Mut List(1) }
    //~ emits: crate::poke(crate::Wide__Lent::W(crate::Ab__Lent::A(&mut a)));
    poke(W a)
}

//--- a_root_generic_union_is_an_enum_over_its_arms
type Arm(l) = Seen (Str in l) | Count Int

//~ emits: pub enum Arm<A_arm0, A_arm1> {
//~ emits: pub fn first_or_size(s: &str, mut n: i32) -> crate::Arm<&str, i32> {
fn first_or_size(s: Str, n: Int) [] -> Arm(s) => s {
    if n > 0 {
        return Count n
    }
    return Seen s
}

fn main() -> None {
    let w = "w"
    let _a = first_or_size(w, 1)
}

//--- a_union_arm_copied_from_a_place_of_mut_elements_is_refused
// [rs-mut-field] Kotlin's arm shares `ps`'s elements; Rust's would be a copy.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn main() -> None {
    let ps: Mut List<Mut P> = Mut List(Mut P { n: 1 })
    //~ refused[rs-mut-field:copied-union]
    let _v: Verdict<List<Mut P>> = Good ps
    let _n = size(ps)
}

//--- a_union_arm_assigned_from_a_place_of_mut_elements_is_refused
// [rs-mut-field] So is one assigned. (A struct literal's field moves its
// value, so `H { v: Good ps }` consumes `ps`.)
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn main() -> None {
    let ps: Mut List<Mut P> = Mut List(Mut P { n: 1 })
    let v: Verdict<List<Mut P>> = Bad "no"
    //~ refused[rs-mut-field:copied-union]
    v = Good ps
    let _n = size(ps)
}

//--- a_union_arm_from_a_place_written_later_is_refused
// [rs-mut-field] A write into the place after the union is built would miss
// the copy, and `_v` itself would be a copy of the arm's elements. (Reading
// the union after the write is the checker's `fate-poison`; the refusal does
// not depend on it.)
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn main() -> None {
    let ps: Mut List<Mut P> = Mut List(Mut P { n: 1 })
    //~ refused[rs-mut-field:copied-union]
    //~ refused[rs-mut-field:copied-binding]
    let _v: Verdict<List<Mut P>> = Good ps
    for p in ps { p.n = 5 }
}

//--- a_union_arm_from_a_place_read_once_is_emitted
// [rs-mut-field] A local read only there is no other name for the arm.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn main() -> None {
    let ps: Mut List<Mut P> = Mut List(Mut P { n: 1 })
    //~ emits: crate::Verdict::Good(ps.clone());
    let _v: Verdict<List<Mut P>> = Good ps
}

//--- an_enum_parameter_with_mut_elements_below_a_tag_is_lent_mutably
// [rs-mut-field] A declared union's parameter whose arm holds `Mut` elements
// and is written through is `&mut Enum`, and so is a binding of it handed to
// a writer: a copy would write a value of its own.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

//~ emits: pub fn bump(v: &mut crate::Verdict<Vec<crate::P>>) {
fn bump(v: Verdict<List<Mut P>>) -> None {
    if v is Good v_good { for p in v_good { p.n += 10 } }
}

fn via_alias(v: Verdict<List<Mut P>>) -> None {
    //~ emits: let mut w = &mut *v;
    let w = v
    bump(w)
}

fn main() -> None {
    let v: Verdict<List<Mut P>> = Good(Mut List(Mut P { n: 1 }))
    //~ emits: crate::via_alias(&mut v);
    via_alias(v)
}

//--- an_enum_parameter_with_mut_elements_below_a_tag_as_a_read_only_fn_value_is_refused
// [rs-mut-field] The fn takes the parameter mutably and the fn type read-only.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn bump(v: Verdict<List<Mut P>>) -> None {
    if v is Good v_good { for p in v_good { p.n += 10 } }
}

fn apply(f: (v: Verdict<List<Mut P>>) -> None, v: Verdict<List<Mut P>>) -> None {
    f(v)
}

fn main() -> None {
    let v: Verdict<List<Mut P>> = Good(Mut List(Mut P { n: 1 }))
    //~ refused[rs-mut-field:fn-value]
    apply(bump, v)
}
