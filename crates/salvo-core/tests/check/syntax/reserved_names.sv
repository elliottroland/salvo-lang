// [name-reserved] A name ending in `_` is the compiler's: the lexer refuses
// one wherever a program writes it, declaring or using, and the name is still
// read as written, so the program is checked on and every such name in it is
// reported. `_` alone, the placeholder, and a leading underscore stay legal.

//--- a_struct_and_its_field
//~ error[name-reserved:trailing-underscore]
struct Point_ {
    //~ error[name-reserved:trailing-underscore]
    x_: Int
}

//~ error[name-reserved:trailing-underscore]
fn make() -> Point_ {
    //~ error[name-reserved:trailing-underscore]
    //~ error[name-reserved:trailing-underscore]
    let p = Point_ { x_: 1 }
    //~ error[name-reserved:trailing-underscore]
    let _x = p.x_
    return p
}

//--- a_type_and_a_qualifier
//~ error[name-reserved:trailing-underscore]
type Shape_ = Int | Str

//~ error[name-reserved:trailing-underscore]
qualifier Small_ for Int

//~ error[name-reserved:trailing-underscore]
//~ error[name-reserved:trailing-underscore]
fn area(_s: Shape_, _n: Small_ Int) -> None {
}

//--- an_effect_its_member_and_a_handler
//~ error[name-reserved:trailing-underscore]
effect Log_ {
    //~ error[name-reserved:trailing-underscore]
    //~ error[name-reserved:trailing-underscore]
    //~ error[name-reserved:trailing-underscore]
    fn log_(m_: Str) -> None => m_
}

//~ error[name-reserved:trailing-underscore]
//~ error[name-reserved:trailing-underscore]
handler Quiet_ for Log_ {
    //~ error[name-reserved:trailing-underscore]
    //~ error[name-reserved:trailing-underscore]
    fn log_(_m_: Str) -> None {
    }
}

//--- a_namespace
//~ error[name-reserved:trailing-underscore]
namespace Geo_ {
    struct Line {
        a: Int
    }
}

//--- a_fn_its_parameters_and_its_locals
//~ error[name-reserved:trailing-underscore]
//~ error[name-reserved:trailing-underscore]
//~ error[name-reserved:trailing-underscore]
//~ error[name-reserved:trailing-underscore]
fn first_<T_>(xs_: List<T_>) [Console] -> Int {
    //~ error[name-reserved:trailing-underscore]
    let n_ = 1
    //~ error[name-reserved:trailing-underscore]
    //~ error[name-reserved:trailing-underscore]
    for _i_ in xs_ {
        //~ error[name-reserved:trailing-underscore]
        n_ += 1
    }
    //~ error[name-reserved:trailing-underscore]
    //~ error[name-reserved:trailing-underscore]
    let f = (y_: Int) -> y_ + 1
    //~ error[name-reserved:trailing-underscore]
    println("${n_}")
    //~ error[name-reserved:trailing-underscore]
    return f(n_)
}

//--- an_import_path
//~ error[name-reserved:trailing-underscore]
//~ error[mod-import:unresolved]
import std/core/list_

//--- a_name_of_underscores_only
//~ error[name-reserved:trailing-underscore]
fn ignored(__: Int) -> None {
}

//--- the_placeholder_and_leading_underscores_are_legal
fn pick(_unused: Int, __raw: Int) -> Int {
    let _ = __raw
    let _a_b = 2
    let __x = _a_b + 1
    return __x
}
