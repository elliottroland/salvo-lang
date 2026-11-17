// A struct whose type states a claim between two writable projection
// fields: Projections.md's `Split` and `split_at` [qual-depend-field]
// [ref-disjoint] [proj-root-slot] [var-let-destructure].

//--- a_split_is_declared_built_and_destructured
// [qual-depend-field] A claim about which place a projection sibling is
// survives writes through it, so `right: Disjoint(left)` may name a `proj
// Mut` sibling. [assert-fn] The `assert!` over a generic `T` needs no
// `to_str` of its own. [var-let-destructure] Destructuring binds the
// writable fields as positions and keeps the claim between the names, so
// both halves are written through; another projection of the root falls.
struct Split<T>(a) {
    left: proj(a) Mut Array<T>,
    right: Disjoint(left) proj(a) Mut Array<T>
}

fn split_at<T>(xs: Mut Array<T>, at: Idx(xs) Int) -> Split<T>(xs) {
    let left = xs[0..at]
    let right = xs[at..size(xs)]
    assert!(right is Disjoint(left))
    return Split { left: left, right: right }
}

fn main() -> None {
    let xs = array_of(5, 3, 8, 1, 9, 2)
    let at = 3
    assert!(at is Idx(xs))
    let { left, right } = split_at(xs, at)
    sort(left)
    sort(right)
    sort(left)
    left[0] = 7
    right[0] = 4
    let s = split_at(xs, at)
    let { left: low, right: high } = s
    let other = xs[0..1]
    sort(low)
    sort(high)
    let _n = size(s.left)
    //~ error[fate-poison:shared-root]
    let _m = size(other)
}

//--- a_literal_needs_the_proof
// [qual-depend-field] Without the `assert!`, the literal stores a `right`
// nothing proves apart from `left`.
struct Split<T>(a) {
    left: proj(a) Mut Array<T>,
    right: Disjoint(left) proj(a) Mut Array<T>
}

fn split_at<T>(xs: Mut Array<T>, at: Idx(xs) Int) -> Split<T>(xs) {
    let left = xs[0..at]
    let right = xs[at..size(xs)]
    //~ error[qual-depend-field:unproven-claim]
    return Split { left: left, right: right }
}

//--- halves_with_no_claim_might_overlap
// [fate-elem-distinct] Two writable fields with no claim between them are
// two projections that might overlap: a write through one poisons the
// other.
struct Halves<T>(a) {
    left: proj(a) Mut Array<T>,
    right: proj(a) Mut Array<T>
}

fn halves<T>(xs: Mut Array<T>, at: Idx(xs) Int) -> Halves<T>(xs) {
    return Halves { left: xs[0..at], right: xs[at..size(xs)] }
}

fn main() -> None {
    let xs = array_of(5, 3, 8, 1)
    let at = 2
    assert!(at is Idx(xs))
    let { left, right } = halves(xs, at)
    sort(left)
    //~ error[fate-poison:shared-root]
    sort(right)
}

//--- a_claim_about_a_projections_contents_is_still_refused
// [qual-depend-field] Only a claim about which place the sibling is spares
// a `Mut` projection: a writable list may change size under an `Idx`.
struct Cursor<T>(a) {
    items: proj(a) Mut List<T>,
    //~ error[qual-depend-field:mutable-sibling]
    at: Idx(items) Int
}
