// [rs-union-recursive] A recursive named union is an enum whose arms that hold it hold their
// payload boxed: the enum has a size, and an arm test is the variant.

//--- the_arms_that_hold_the_union_are_boxed
//~ emits: pub enum Expr {
//~ emits:     Num(i32),
//~ emits:     Add(Box<(crate::main::Expr, crate::main::Expr)>),
//~ emits:     Neg(Box<crate::main::Expr>),
//~ emits:     Wrap(Box<Option<crate::main::Expr>>),
type Expr = Num Int | Add (Expr, Expr) | Neg Expr | Wrap Expr?

//~ emits: crate::main::Expr::Neg(Box::new(
fn negate(e: Expr) -> Expr => !e {
    return Neg e
}

//~ emits: crate::main::Expr::Neg(__v_) => &**__v_
fn inner(e: Expr) -> Int => e {
    return when e {
        is Neg e_neg { inner(e_neg) }
        is Num e_num { e_num }
        is Add { 0 }
        is Wrap { 0 }
    }
}

//--- a_list_of_the_union_needs_no_box
//~ emits: Block(Vec<crate::main::Doc>),
type Doc = Text Str | Block List<Doc>

fn count(d: Doc) -> Int => d {
    return 1
}
