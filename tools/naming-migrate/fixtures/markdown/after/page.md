# A page

```salvo
import std/heap

fn main() {
    let xs = List.new(1, 2)
    let n = core/list/size(xs)
}
```

```text
import std.not.rewritten
List(1, 2)
```

```salvo
let ys = List.mut<Int>()
```

```no-check
let zs = Map.new("a": 1)
```

Prose with `List(1)` and `size@core.list(xs)` inline is untouched.
