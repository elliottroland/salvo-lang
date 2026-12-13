// [union-join-rows] Two instances of one union whose rows differ join to the instance whose row is
// the union of the rows; instances that differ in another argument do not.

//--- two_rows_join_to_their_union
struct ParseError { at: Int }
struct IoError { code: Int }

fn a(n: Int) [] -> Result<Int, ParseError> { return Err ParseError { at: n } }
fn b(n: Int) [] -> Result<Int, IoError> { return Ok n }
fn c(n: Int) [] -> Result<Int> { return Ok n }

fn joined(k: Bool) [] -> Int {
    let _r = if k { a(1) } else { b(1) }
    //~ type[Result<Int, IoError | ParseError>]
    type?(_r)
    let _s = if k { a(1) } else { c(1) }
    //~ type[Result<Int, ParseError>]
    type?(_s)
    return 0
}

//--- another_argument_that_differs_is_no_rows_join
struct ParseError { at: Int }

fn a(n: Int) [] -> Result<Int, ParseError> { return Ok n }
fn b(n: Int) [] -> Result<Str, ParseError> { return Ok "x" }

fn joined(k: Bool) [] -> Int {
    //~ error[type-union:tag-payload-conflict]
    let _r = if k { a(1) } else { b(1) }
    return 0
}

//--- a_join_over_more_branches_and_into_a_wider_type
struct A { a: Int }
struct B { b: Int }
struct C { c: Int }

fn a() [] -> Result<Int, A> { return Ok 1 }
fn b() [] -> Result<Int, B> { return Ok 2 }

fn three(k: Int) [] -> Int {
    let _j = when {
        k == 0 { a() }
        k == 1 { b() }
        else { return 0 }
    }
    //~ type[Result<Int, A | B>]
    type?(_j)
    return 1
}

fn wider(c: Bool) [] -> Result<Int, A | B | C> {
    let w: Result<Int, A | B | C> = if c { a() } else { b() }
    return w
}

//--- a_generic_row_stays_as_it_was
struct A { a: Int }

fn g<E>(c: Bool, x: Result<Int, E>, y: Result<Int, A>) [] -> Int => x, y {
    //~ error[type-union:tag-payload-conflict]
    let _j = if c { x } else { y }
    return 0
}
