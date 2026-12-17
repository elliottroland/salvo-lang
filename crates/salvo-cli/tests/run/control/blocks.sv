// block expressions [expr-block]: a `{ … }` where an expression or a
// statement starts runs its statements in a scope of their own and is valued
// as its last line.

//--- blocks_compute_values

struct Res {
    name: Str
}

struct A {
    n: Int
}

struct B {}

// A block's value is converted where it is used, as an arm's is: wrapped into
// a union, and a narrowed name widened back to an optional.
fn wrap(x: Int?) -> Int? {
    let ab: A | B = {
        A { n: 1 }
    }
    if ab is B {
        return None
    }
    if x is None {
        return None
    }
    let back: Int? = {
        x
    }
    return back
}

fn add(x: Int) -> Int {
    return x + 1
}

fn early(x: Int?) -> Int {
    let v = {
        if x is None {
            return -1
        }
        let Some x_some = x
        x_some * 10
    }
    return v
}

fn first_even(xs: List<Int>) -> Int {
    let found = Mut List<Int>()
    for x in xs {
        // A `continue` and a `break` inside a block leave the loop's
        // iteration, as they would written in place.
        {
            if x % 2 != 0 {
                continue
            }
            found.add(x)
            break
        }
    }
    return found.size()
}

fn main() [use] {
    use StdConsole()
    let doubled = {
        let a = 21
        a * 2
    }
    println("${doubled}")
    let added = add({
        let q = 2
        q * 3
    })
    println("${added}")
    println("${early(None)} ${early(4)}")
    let nested = {
        let inner = {
            let c = 2
            c + 1
        }
        inner * 100
    }
    println("${nested} ${ { "inline" } }")
    {
        let t = "first scope"
        println(t)
    }
    {
        let t = "second scope"
        println(t)
    }
    let r = {
        let made = Res { name: "kept" }
        made
    }
    println(r.name)
    println("${first_even(List(1, 3, 4, 6))}")
    println("${wrap(9) ?: 0} ${wrap(None) ?: 0}")
}

type AOrB = A | B
//= stdout
//= 42
//= 7
//= -1 40
//= 300 inline
//= first scope
//= second scope
//= kept
//= 1
//= 9 0
