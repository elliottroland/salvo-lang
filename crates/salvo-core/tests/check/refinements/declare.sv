// FILE: store.sv
export struct Store<T> canbe Mut {
    value: T
}

export fn push<T>(s: Mut Store<T>, value: T) [] -> None => s: Mut, !value {
    s.value = value
}

export qualifier Ordered<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}
// FILE: main.sv
// What a refinement declaration may say [qual-refn] [qual-refn-match]: which
// function it is about, which parameter, and which claim. (std has its own
// `NonEmpty` and `Sorted`, of `List`; the store's claims are named apart.)

import store/Store
import store/push
import store/Ordered

// [qual-refn-match] Matching is positional by base type (user decision
// 2026-10-12), a loose gate — not an exact-signature match. A different
// parameter *name* still matches, and a compatible base still matches; only
// a genuinely non-matching shape, a missing fn, or a deduction naming a
// non-parameter is an error.
qualifier RenamedParam<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

refn push<T>(store: Mut Store<T>, value: T) => store: +RenamedParam

qualifier NoMut<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

refn push<T>(s: Store<T>, value: T) => s: +NoMut

qualifier Wildcard<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

refn push<T>(s: Mut Store<T>, *) => s: +Wildcard

qualifier NoSuchFn<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-refn-match:no-function]
refn shove<T>(s: Mut Store<T>, value: T) => s: +NoSuchFn

qualifier NotAParam<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-refn:unknown-param]
refn push<T>(s: Mut Store<T>, value: T) => other: +NotAParam

// [qual-refn-match] A type parameter has to be bound, and the diagnostic
// names the remedy rather than reporting a shape mismatch: `U` is neither
// the qualifier's parameter nor the refinement's own.
qualifier Unbound<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-refn-match:unknown-type]
refn push(s: Mut Store<U>, value: U) => s: +Unbound

// [qual-refn] A qualifier may only speak about its *own* claim. That is
// what makes "opting into a qualifier opts into its refinements" honest,
// and it is why conflicts reduce to two qualifiers that cannot co-apply.
// `Ordered` is declared in `store.sv`, so no qualifier of this file owns it.
qualifier Stocked<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-refn:foreign-qualifier]
refn push<T>(s: Mut Store<T>, value: T) => s: +Ordered

// [qual-refn] Only *state* qualifiers can be refined [qual-subject]:
// provenance cannot be invalidated in the first place, and the compiler's
// own qualifiers carry representation choices — `Mut` is not even erased,
// so handing one out is not a refinement's business. Inside a qualifier body
// the own-claim rule fires first, which makes the same point: a qualifier
// speaks only for itself.
provenance qualifier Trusted<T> for Store<T>

qualifier Vouched<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-refn:foreign-qualifier]
refn push<T>(s: Mut Store<T>, value: T) => s: +Trusted

qualifier Mutable<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-refn:foreign-qualifier]
refn push<T>(s: Mut Store<T>, value: T) => s: +Mut

// [qual-refn] There is nothing to refine about a parameter the call takes
// away: a caller knows nothing about a moved value afterwards.
qualifier Taken<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-refn:moved-param]
refn push<T>(s: Mut Store<T>, value: T) => value: +Taken

//--- the claim has to be about the parameter's type
// FILE: store.sv
export struct Store<T> canbe Mut {
    value: T
}
// FILE: main.sv
import store/Store

// [qual-refn] The claim has to be about the parameter's type [qual-of].
qualifier Counted<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

//~ error[qual-of:wrong-subject]
refn tally(text: Str) => text: +Counted

fn tally(text: Str) [] -> Int => text {
    return 0
}
