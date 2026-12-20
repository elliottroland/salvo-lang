// [union-refusal] A call on a union no overload takes whole runs on the
// operand's arm, and an arm that is itself a declared union (`Json` in `Json
// | Str`) reaches that union's own function: `show(Json)` runs for every
// `Json` value. A bare `show<T>` takes the whole union, so it is chosen and
// the arms' functions are not reached; a hand-written `when` still reaches
// them. This records today's behavior (COMPLETED.md "Design record: unions and `over`", section 10, E1 and
// E2; section 9 item 5); `over` is the way to ask for the arms explicitly.
//
// Compile-and-run data ([test-run-data]).

//--- a sub-union's function reached by arm dispatch
struct Num { n: Int }
struct Txt { t: Str }
struct Nul { }
type Json = Num | Txt | Nul

fn Json.show(j: Json) -> Str {
    return "json"
}

fn Str.show(s: Str) -> Str {
    return "str"
}

fn by_hand(u: Json | Str) -> Str {
    return when u {
        is Json u_json { show(u_json) }
        is Str u_str { show(u_str) }
    }
}

fn both(u: Json | Str) -> Str {
    return "${show(u) over *} ${by_hand(u)}"
}

fn main() [use] {
    use StdConsole()
    println(both(Num { n: 1 }))
    println(both(Txt { t: "t" }))
    println(both(Nul { }))
    println(both("s"))
}

type JsonOrStr = Json | Str
//= stdout
//= json json
//= json json
//= json json
//= str str

//--- a bare generic takes the union whole
struct Num { n: Int }
struct Txt { t: Str }
struct Nul { }
type Json = Num | Txt | Nul

fn Json.show(j: Json) -> Str {
    return "json"
}

fn Str.show(s: Str) -> Str {
    return "str"
}

fn show<T>(x: T) -> Str {
    return "generic"
}

fn by_hand(u: Json | Str) -> Str {
    return when u {
        is Json u_json { show(u_json) }
        is Str u_str { show(u_str) }
    }
}

fn both(u: Json | Str) -> Str {
    return "${show(u)} ${by_hand(u)}"
}

fn main() [use] {
    use StdConsole()
    println(both(Num { n: 1 }))
    println(both(Txt { t: "t" }))
    println(both(Nul { }))
    println(both("s"))
}

type JsonOrStr = Json | Str
//= stdout
//= generic json
//= generic json
//= generic json
//= generic str
