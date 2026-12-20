// [call-over] The calls an `over` clause may carve, as docs/language/Unions.md
// "Choosing the arms yourself" writes them: a name, a dot call, explicit type
// arguments, a `@`-scoped name, an effect member, a namespaced function.

fn calls(u: Json | Str, n: Int | Str, s: Shape) -> None {
    let a = show(u) over Json | Str
    let b = u.show() over Json | *
    let c = parse<Int>(u) over Json | Str
    let d = main/show(u) over Json | Str
    let e = u.(main/show)() over *
    let f = Fs.close(u) over Json | Str
    let g = Geo.area(s) over *
    let h = pad(n, 2) over Int | Str
}

type JsonOrStr = Json | Str
type IntOrStr = Int | Str
