// [rs-str-borrow] [str-slice] A borrowed string is a `&str`: a kept `Str`
// parameter, a `Str in s` result and a slice `substr` answers alike, and
// a list of string projections is a `Vec<&str>`. `copy` of one is
// `.to_string()`.

//--- a_string_slice_is_a_str_borrow
fn first(s: Str) -> Str in s {
    //~ emits: pub fn first(s: &str) -> &str {
    return substr(s, 0, 1) ?: unreachable!()
}

fn heads(s: Str) -> Mut List<Str in s> {
    //~ emits: pub fn heads(s: &str) -> Vec<&str> {
    let out = Mut List<Str in s>()
    add(out, substr(s, 0, 1) ?: unreachable!())
    return out
}

fn owned(s: Str) -> Str {
    //~ emits: return (crate::first(s)).to_string();
    return copy(first(s))
}

fn main() -> None {
    let text = "salvo"
    let _f = first(text)
    let _h = heads(text)
    let _o = owned(text)
}
