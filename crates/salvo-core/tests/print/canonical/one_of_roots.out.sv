// [proj-type] [proj-root-slot] A root that may be one of several places
// prints its places with ` | `: in a projection, beside a slot, and in a
// struct's roots, where commas keep separating distinct roots.
fn pick(xs: List<Str>, ys: List<Str>) -> proj(xs | ys) Str? {}

fn slotted<T>(xs: Mut List<proj(?r) T>, squad: List<T>) -> proj(?r | squad) T {}

fn locals(t: Str, s: Str) -> None {
    let _e: Two(t | s) = make()
    let _p: Pair<Int, Int>(t | s, s) = make()
}
