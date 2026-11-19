// nested patterns [var-let-destructure]
//
// A struct pattern's field takes any pattern after its `:`, and a tuple
// element any pattern, so patterns nest either way, in a `let` and in a `for`
// head alike: a struct inside a struct, a tuple inside a struct, a struct
// inside a tuple. Owned values give up their parts (a linear handle is moved
// out and closed), borrowed ones are read through.

//--- nested_struct_and_tuple_patterns

struct Pair<A, B> { first: A, second: B }
struct Point { x: Int, y: Int }
struct Segment { from: Point, to: Point, label: Str }
struct Pin { at: (Int, Int), name: Str }

linear struct Handle { fd: Int }
linear struct Slot { handle: Handle, tag: Str }
linear struct Entry { first: Int, second: Slot }

fn close(h: Handle) [Console] -> None => !h {
    println("close ${h.fd}")
}

fn drop_slot(s: Slot) [Console] -> None => !s {
    let { handle, tag: _ } = s
    close(handle)
}

fn drop_entry(e: Entry) [Console] -> None => !e {
    let { first: _, second: { handle, tag: _ } } = e
    close(handle)
}

fn length(s: proj(?root) Segment) [] -> Int {
    let { from: { x: x0, y: y0 }, to: { x: x1, y: y1 } } = s
    return (x1 - x0) + (y1 - y0)
}

fn main() [use] -> None {
    use StdConsole
    let seg = Segment { from: Point { x: 1, y: 2 }, to: Point { x: 4, y: 6 }, label: "s" }
    let { from: { x, y: _ }, to: { y }, label } = seg
    println("${label} ${x} ${y} ${length(seg)}")
    let { at: (row, _), name } = Pin { at: (3, 4), name: "pin" }
    println("${name} ${row}")
    let (n, { first: { x: px }, second: (flag, word) }) = (9, Pair<Point, (Bool, Str)> { first: Point { x: 5, y: 0 }, second: (true, "w") })
    println("${n} ${px} ${flag} ${word}")
    let segs = List(
        Segment { from: Point { x: 0, y: 0 }, to: Point { x: 1, y: 1 }, label: "a" },
        Segment { from: Point { x: 2, y: 3 }, to: Point { x: 5, y: 7 }, label: "b" }
    )
    for { from: { x: fx }, to: { y: ty }, label: l } in segs {
        println("${l} ${fx} ${ty}")
    }
    for { label: l, from: { x: fx, y: fy } } in iter(segs) {
        println("${l} ${fx}${fy}")
    }
    let pins = List(Pin { at: (1, 2), name: "p" }, Pin { at: (3, 4), name: "q" })
    for { at: (r, c), name: pn } in pins {
        println("${pn} ${r} ${c}")
    }
    let pairs = List((0, Pin { at: (5, 6), name: "r" }), (1, Pin { at: (7, 8), name: "s" }))
    for (i, { at: (_, c), name: _ }) in pairs {
        println("${i} ${c}")
    }
    let { handle, tag } = Slot { handle: Handle { fd: 3 }, tag: "slot" }
    println(tag)
    close(handle)
    let (k, { handle: h4, tag: _ }) = (1, Slot { handle: Handle { fd: 4 }, tag: "t" })
    println("${k} ${h4.fd}")
    close(h4)
    let slots = List(Entry { first: 7, second: Slot { handle: Handle { fd: 5 }, tag: "u" } })
    for { first, second: { handle: h, tag: t } } in slots {
        println("${first} ${t}")
        close(h)
    }
    drop_slot(Slot { handle: Handle { fd: 6 }, tag: "v" })
    drop_entry(Entry { first: 8, second: Slot { handle: Handle { fd: 7 }, tag: "w" } })
}
//= stdout
//= s 1 6 7
//= pin 3
//= 9 5 true w
//= a 0 1
//= b 2 7
//= a 00
//= b 23
//= p 1 2
//= q 3 4
//= 0 6
//= 1 8
//= slot
//= close 3
//= 1 4
//= close 4
//= 7 u
//= close 5
//= close 6
//= close 7
