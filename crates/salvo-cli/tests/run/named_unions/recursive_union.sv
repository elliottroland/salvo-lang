// [union-recursive] A named union that holds itself: built, matched and recursed over on both
// backends. A name narrowed to an arm is its payload where the payload fits, also after a
// narrowing inside it, so `eval(e)` recurses on the child.

//--- an_expression_tree
type Expr = Num Int | Add (Expr, Expr) | Neg Expr | Wrap Expr?

fn eval(e: Expr) -> Int => e {
    return when e {
        is Num { e }
        is Add { eval(e.0) + eval(e.1) }
        is Neg { 0 - eval(e) }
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
        return 1 + depth(e)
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
