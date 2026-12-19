Another group's edits inside a member go with it:

```salvo
import std.fs

struct Shelf {
    items: List<Int>

    fn count(s: Shelf) -> Int {
        return size@core.list(s.items)
    }

    refn add@core.list(list: Mut List<T>, elem: T) => list: +NonEmpty
}
```
