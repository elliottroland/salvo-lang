// [let-const] A `const` binding cannot be reassigned, but a `Mut` value it
// holds is changed in place: the demo's `to_str(json: Json.Array)` shape.

//--- const_bindings

struct Player canbe Mut { hp: Int, name: Str }

fn render(xs: List<Int>) -> Str {
    const str = Mut Str("[")
    let remaining = xs.size()
    for x in xs {
        str.append("${x}")
        if remaining-- > 1 {
            str.append(", ")
        }
    }
    str.append("]")
    return str
}

fn main() [use] -> None {
    use StdConsole
    const p = Mut Player { hp: 3, name: "a" }
    p.hp = 1
    p.hp++
    const (a, b) = (7, "x")
    const { hp, name } = Player { hp: 9, name: "q" }
    const n: Int = 2
    println(render(List(1, 2, 3)))
    println("${p.hp} ${a} ${b} ${hp} ${name} ${n}")
}
//= stdout
//= [1, 2, 3]
//= 2 7 x 9 q 2
