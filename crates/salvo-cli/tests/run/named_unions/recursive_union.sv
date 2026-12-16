// [union-recursive] A named union that holds itself: built, matched and recursed over on both
// backends. A name narrowed to an arm keeps the arm, and `eval(e)` could take it as the `Expr`
// it is or as the `Expr` it holds, so the recursion on the child says so: `eval(e :: -Neg)`.
// After a narrowing inside the payload (`Wrap Expr?` past `None`) the name is the child.

//--- an_expression_tree
type Expr = Num Int | Add (Expr, Expr) | Neg Expr | Wrap Expr?

fn eval(e: Expr) -> Int => e {
    return when e {
        is Num { e }
        is Add { eval(e.0) + eval(e.1) }
        is Neg { 0 - eval(e :: -Neg) }
        is Wrap {
            if e is None {
                0
            } else {
                eval(e)
            }
        }
    }
}

fn depth(e: Expr) -> Int => e {
    if e is Neg {
        return 1 + depth(e :: -Neg)
    }
    if e is Add {
        let l = depth(e.0)
        let r = depth(e.1)
        return 1 + (if l > r { l } else { r })
    }
    return 0
}

fn negate(e: Expr) -> Expr => !e {
    return Neg e
}

fn main() [use] -> None {
    use StdConsole()
    let one: Expr = Num 1
    let two: Expr = Num 2
    let s: Expr = Add((one, two))
    let n = negate(copy(s))
    let w: Expr = Wrap n
    let z: Expr = Wrap None
    println("${eval(s)} ${eval(n)} ${eval(w)} ${eval(z)}")
    println("${depth(negate(negate(Num 4)))}")
}
//= stdout
//= 3 -3 -3 0
//= 2

//--- a_generic_tree
type Tree<T> = Leaf T | Node (Tree<T>, Tree<T>)

fn sum(t: Tree<Int>) -> Int => t {
    return when t {
        is Leaf { t }
        is Node { sum(t.0) + sum(t.1) }
    }
}

fn leaves(t: Tree<Str>) -> Str => t {
    return when t {
        is Leaf { t }
        is Node { "${leaves(t.0)},${leaves(t.1)}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Tree<Int> = Leaf 1
    let b: Tree<Int> = Leaf 2
    let c: Tree<Int> = Node((a, b))
    let d: Tree<Int> = Leaf 3
    println("${sum(Node((c, d)))}")
    let x: Tree<Str> = Leaf "x"
    let y: Tree<Str> = Leaf "y"
    println(leaves(Node((x, y))))
}
//= stdout
//= 6
//= x,y

//--- a_list_of_itself
type Doc = Text Str | Block List<Doc>

fn render(d: Doc) -> Str => d {
    return when d {
        is Text { d }
        is Block {
            let out = "["
            for c in d {
                out = "${out}${render(c)}"
            }
            "${out}]"
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Doc = Text "a"
    let b: Doc = Text "b"
    let inner: Doc = Block(List(b))
    let doc: Doc = Block(List(a, inner))
    println(render(doc))
}
//= stdout
//= [a[b]]

//--- a_map_of_itself_with_tags_named_like_types
// [union-tag-scope] A declaration's own tag wins over a type of its name (`Bool Bool`); the
// union recurses through a `Map` and a `List`, and is copied entry by entry into a map.
type Value = (
    S Str
    | M Map<Str, Value>
    | L List<Value>
    | Bool Bool
    | Null Bool
)

fn show(v: Value) -> Str => v {
    return when v {
        is S v_s { "\"${v_s}\"" }
        is Value.Bool v_bool { "${v_bool}" }
        is Value.Null { "null" }
        is L v_l { "[${size(v_l)}]" }
        is M v_m { "{${size(v_m)}}" }
    }
}

fn rebuild(item: Map<Str, Value>) -> Map<Str, Value> => item {
    let out: Mut Map<Str, Value> = Mut Map()
    for { key, value } in item {
        put(out, copy(key), copy(value))
    }
    let result: Map<Str, Value> = out
    return result
}

fn main() [use] -> None {
    use StdConsole()
    let s: Value = Value.S "x"
    let t: Value = Value.Bool true
    let n: Value = Value.Null true
    let items = List<Value>(Value.S "y", Value.Bool false)
    let l: Value = Value.L items
    let m = rebuild(Map(("a", s), ("b", t), ("c", n), ("d", l)))
    for k in List("a", "b", "c", "d") {
        let v = get(m, k)
        if v is None {
            continue
        }
        println("${k}=${show(copy(v))}")
    }
    println(show(Value.M m))
}
//= stdout
//= a="x"
//= b=true
//= c=null
//= d=[2]
//= {4}
