Stamped members name the stamped function once they are dotted:

```salvo
struct P : Eq<self> by auto {
    a: Int

    fn cmp(x: P, y: P) -> Int by auto
    fn hash(value: P) -> Long by auto/hash
    fn rank(x: P) -> Int by by_age
}
```

A type in a namespace block keeps its members inside it:

```salvo
namespace Shop {
    export struct Item {
        id: Int

        fn code(i: Item) -> Int {
            return i.id
        }
    }
}
```
