Another group's edits inside a member go with it:

```salvo
import std/fs

struct Shelf {
    items: List<Int>
}

fn Shelf.count(s: Shelf) -> Int {
    return core/list/size(s.items)
}

refn core/list/add(list: Mut List<T>, elem: T) => list: +NonEmpty
```
