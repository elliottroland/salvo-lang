// [rs-recursive-struct] A struct that reaches itself through an optional
// field is a record behind a `Box`: the alias is the type every use names, a
// literal builds the boxed record, and the record drops its chain in a loop.

struct Link {
    value: Int
    //~ emits: pub struct LinkRec_ {
    //~ emits: pub type Link = Box<LinkRec_>;
    next: Link?
}

struct Plain {
    //~ !emits: PlainRec_
    value: Int
}

fn chain(head: Link?) -> Link
=> !head {
    //~ emits: return Box::new(crate::LinkRec_ { value: 1i32, next: head });
    return Link { value: 1, next: head }
}

fn plain() -> Plain {
    //~ emits: return crate::Plain { value: 1i32 };
    return Plain { value: 1 }
}

//~ emits: impl Drop for LinkRec_ {
//~ emits: if let Some(c) = self.next.take() { stack.push(c); }

fn main() {
    chain(None)
    plain()
}
