Stamped members name the stamped function once they are dotted:

```salvo
struct P : Eq<self> by auto {
    a: Int

    fn rank(x: P) -> Int by by_age
}

fn P.cmp(x: P, y: P) -> Int by auto/cmp

fn P.hash(value: P) -> Long by auto/hash
```

A type in a namespace block keeps its members inside it:

```salvo
namespace Shop {
    export struct Item {
        id: Int
    }

    export fn Item.code(i: Item) -> Int {
        return i.id
    }
}
```
