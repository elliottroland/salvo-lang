// [proj-query] [proj-assert] `proj?(place)` and `proj!(place: roots)` are
// the flow pass's, stripped before emission: as statements they emit
// nothing (what follows `k`'s binding is `_q`'s), and as a value `proj?` is
// the unit value.

//--- proj_queries_are_stripped
fn main() {
    let xs = List("a")
    let k = get(xs, 0) ?: "none"
    proj?(k)
    proj!(k: xs)
    //~ emits:     };
    //~|     let mut _q: () = ();
    let _q = proj?(k)
    let _m = k
}
