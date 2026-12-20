// [comptime-site-self] [option-arms] Derived functions whose `@[site]` calls leave the
// stamp out: a recursive union's `eq` still recurses through its containers (the `List`'s
// `eq` fills its element's with the stamp), and `Pair`'s arm `Json`, which has no `eq` of
// its own, takes `Json?`'s.

//--- a_recursive_union_compares_through_its_children
struct Leaf : Eq<self> by auto/ { value: Int }
struct Branch : Eq<self> by auto/ { kids: List<Tree> }
type Tree = Leaf | Branch : Eq<self> by auto/

fn leaf(n: Int) [] -> Tree { return Leaf { value: n } }

fn main() [use] -> None {
    use StdConsole()
    let a: Tree = Branch { kids: List(leaf(1), Branch { kids: List(leaf(2)) }) }
    let b: Tree = Branch { kids: List(leaf(1), Branch { kids: List(leaf(2)) }) }
    let c: Tree = Branch { kids: List(leaf(1), Branch { kids: List(leaf(3)) }) }
    println("${a == b} ${a == c} ${leaf(1) == leaf(1)} ${leaf(1) == a}")
}
//= stdout
//= true false true false

//--- a_union_arm_takes_the_optionals_function
struct Num : Eq<self> by auto/ { value: Int }
struct Nul {}
type Json = Num | Nul

fn eq(a: Json?, b: Json?) [] -> Bool => a, b {
    if a is Num a_num {
        if b is Num b_num {
            return a_num.value == b_num.value
        }
        return false
    }
    return a is Nul && b is Nul
}

type Pair = Json | Str

fn eq(a: Pair, b: Pair) [] -> Bool => a, b by auto/eq

fn json(n: Int) [] -> Pair { return Num { value: n } }

fn main() [use] -> None {
    use StdConsole()
    let s: Pair = "x"
    let t: Pair = "y"
    println("${json(1) == json(1)} ${json(1) == json(2)} ${json(1) == s} ${s == s} ${s == t}")
}
//= stdout
//= true false false true false
