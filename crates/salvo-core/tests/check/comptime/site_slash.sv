// [comptime-hygiene] [comptime-site-self] `[site]/name` is the function the stamping site
// sees, as a call and as a value, and `[site canbe self]/name` lets it reach the stamp.
// FILE: deriv.sv
export fns Scored<T> {
    fn score(value: T) -> Int
}

fn twice(f: (Int) -> Int, n: Int) [] -> Int => f, n {
    return f(f(n))
}

export comptime fn score<T is Struct>(value: T) [] -> Int => value {
    let total = 0
    [for field in T.fields] {
        total = total + [site]/bump(value.[field]) + deriv/twice([site]/bump, 1)
    }
    return total
}
// FILE: main.sv
import deriv/

fn bump(n: Int) [] -> Int {
    return n + 1
}

struct Point : Scored<self> by deriv/ {
    x: Int
    y: Int
}

fn main() [] -> None {
    let p = Point { x: 1, y: 2 }
    let _s = score(p)
}

//--- a_site_selector_outside_a_comptime_fn
fn bump(n: Int) [] -> Int {
    return n
}

fn f(x: Int) [] -> Int {
    //~ error[comptime-inline:outside-compfn]
    return [site]/bump(x)
}
