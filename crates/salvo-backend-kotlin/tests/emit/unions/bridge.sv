// [kt-union-bridge] A sealed union meets another class of the same arms arm by arm, each
// pairing proved: by tag when both sides know it, never by the first arm of a matching
// payload when two arms share one (`View Str | Owned Str`).

//--- two_sealed_unions_meet_by_tag
type A = View Str | Owned Str
type B = Owned Str | View Str

fn f(x: A) -> B => !x {
    //~ emits: is A.View -> B.View(it.value as String); is A.Owned -> B.Owned(it.value as String)
    return x ::
}

fn main() [use] -> None {
    use StdConsole()
    let a: A = View "x"
    let b = f(a)
    println(when b {
        is View { "view" }
        is Owned { "owned" }
    })
}
