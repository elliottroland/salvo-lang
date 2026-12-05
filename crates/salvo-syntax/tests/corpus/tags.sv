// [tag-decl] [tag-application] Tag declarations, and tag applications as
// expressions. `tag` is a word only at the start of a declaration, before a
// name: a field, a local and a fn called `tag` keep the name.

// A tag with a payload.
tag Good<T>
export tag Bad<E>
// A tag with none.
tag Timeout

struct Event {
    tag: Str
}

fn tag(e: Event) -> Str { return e.tag }

fn f(x: Int) -> Int { return x }

fn applications(x: Int, e: Event) -> None {
    let tag = tag(e)
    // The payload is the next postfix expression: a name, a call, a field
    // read, a literal, another tag.
    let _a = Good x
    let _b = Good f(x)
    let _c = Good e.tag
    let _d = Good "text"
    let _e = Good Bad x
    // A binary operator takes the application as its operand.
    let _f = Good x + 1
    // The call form, and a payload-less value.
    let _g = Good(x)
    let _h = Timeout
    let _i = Timeout - 1
    // An argument, and a statement that begins with a tag.
    let _j = f(Good x)
    Good tag
    // A qualified struct literal and a qualifier run are what they were.
    let _k = Good Event { tag: "a" }
    let _l = Mut List(1, 2)
}
