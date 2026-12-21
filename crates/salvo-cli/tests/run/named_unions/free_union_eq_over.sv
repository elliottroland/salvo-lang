// [union-derive] An instance of std's `Result` holding a free union has no `eq`: the comparison is
// written per member with `over`, and a pair of different members (or arms) is the `else`.

//--- eq_over_a_free_union_instance
struct A : Eq<self> by auto/ { n: Int }
struct B : Eq<self> by auto/ { n: Int }

fn same(r: Result<Int, A | B>, s: Result<Int, A | B>) [] -> Bool => r, s {
    return eq(r, s) over * else { false }
}

fn main() [use] -> None {
    use StdConsole()
    let a1: Result<Int, A | B> = Err(A { n: 1 })
    let a2: Result<Int, A | B> = Err(A { n: 1 })
    let b1: Result<Int, A | B> = Err(B { n: 1 })
    let o1: Result<Int, A | B> = Ok(1)
    let o2: Result<Int, A | B> = Ok(2)
    println("${same(a1, a2)} ${same(a1, b1)} ${same(o1, o1)} ${same(o1, o2)} ${same(o1, a1)}")
}
//= stdout
//= true false true false false
