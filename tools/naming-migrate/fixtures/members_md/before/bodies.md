# Bodies in prose

An opaque type with refinements, and a generic one with `canbe`:

```salvo
export intrinsic type Bag<T canbe linear> {
    refn add(bag: Mut Bag<T>, elem: T) => bag: +NonEmpty

    // Swap two.
    refn swap<T>(bag: NonEmpty Mut Bag<T>, i: Int, j: Int) => bag: +NonEmpty
}

intrinsic type Handle {
    refn close(h: Handle) => h: +Closed
}
```

A qualifier holds `qualifies`:

```salvo
qualifier Idx<C> for Int {
    fn qualifies(index: Int, c: C) -> Bool {
        return true
    }

    refn add<T>(list: Mut List<T>, elem: T) => list: preserve Idx
}
```

A union and a struct, with a doc comment and a generic function:

```salvo
export type Number = Int | Long {
    // The text of the number.
    fn to_str(value: Number) -> Str => value {
        return "n"
    }

    fn raw(value: Number) -> Int {
        return 0
    }
}

struct Pair<A, B> {
    first: A
    second: B

    fn flip<A, B>(p: Pair<A, B>) -> Pair<B, A> {
        return Pair { first: p.second, second: p.first }
    }
}
```

Two bodies that cannot move cleanly stay:

```salvo
struct Twice {
    n: Int

    fn n_of(t: Twice) -> Int { return t.n }
}

fn Twice.n_of(t: Twice) -> Int { return t.n }
```
