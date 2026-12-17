// [union-recursive] A named union that holds itself: built, matched and recursed over on both
// backends. A name narrowed to an arm keeps the arm, and `eval(e)` could take it as the `Expr`
// it is or as the `Expr` it holds, so the recursion on the child says so: `eval(e :: -Neg)`.
// After a narrowing inside the payload (`Wrap Expr?` past `None`) the name is the child.

//--- an_expression_tree
type Expr = Num Int | Add (Expr, Expr) | Neg Expr | Wrap Expr?

fn eval(e: Expr) -> Int => e {
    return when e {
        is Num e_num { e_num }
        is Add e_add { eval(e_add.0) + eval(e_add.1) }
        is Neg e_neg { 0 - eval(e_neg) }
        is Wrap e_wrap {
            if e_wrap is Some e_wrap_some {
                eval(e_wrap_some)
            } else {
                0
            }
        }
    }
}

fn depth(e: Expr) -> Int => e {
    if e is Neg e_neg2 {
        return 1 + depth(e_neg2)
    }
    if e is Add e_add2 {
        let l = depth(e_add2.0)
        let r = depth(e_add2.1)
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
        is Leaf t_leaf { t_leaf }
        is Node t_node { sum(t_node.0) + sum(t_node.1) }
    }
}

fn leaves(t: Tree<Str>) -> Str => t {
    return when t {
        is Leaf t_leaf2 { copy(t_leaf2) }
        is Node t_node2 { "${leaves(t_node2.0)},${leaves(t_node2.1)}" }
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
        is Text d_text { copy(d_text) }
        is Block d_block {
            let out = "["
            for c in d_block {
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
        let Some v_some = v
        println("${k}=${show(copy(v_some))}")
    }
    println(show(Value.M m))
}
//= stdout
//= a="x"
//= b=true
//= c=null
//= d=[2]
//= {4}
