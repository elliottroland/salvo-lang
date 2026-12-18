# A page

```salvo
import std.heap

fn main() {
    let xs = List(1, 2)
    let n = size@core.list(xs)
}
```

```text
import std.not.rewritten
List(1, 2)
```

```salvo
let ys = Mut List<Int>()
```

```no-check
let zs = Map("a": 1)
```

Prose with `List(1)` and `size@core.list(xs)` inline is untouched.
