// [type-no-cycle-optional] [rs-recursive-struct] A struct may refer to itself
// through an optional: a linked chain, a binary tree, a mutually recursive pair
// and an alias of an optional are built, read, narrowed, compared, mutated and
// printed on both backends, and a chain of 10^5 is dropped without a stack
// overflow on Rust.
//
// Compile-and-run data ([test-run-data]).

//--- recursive_optional_structs
struct Link : Hashed<self> by auto/ {
    value: Int
    next: Link?
}

struct Tree {
    key: Int
    left: Tree?
    right: Tree?
}

struct Dir {
    name: Str
    parent: File?
}

struct File {
    name: Str
    dir: Dir
}

type Stack = Link | None

struct Holder {
    top: Stack
}

fn chain(n: Int) -> Link? {
    let head: Link? = None
    let i = 0
    while i < n {
        head = Link { value: i, next: head }
        i = i + 1
    }
    return head
}

fn sum(head: Link?) -> Int {
    let total = 0
    let cur = head
    while cur is Link l {
        total = total + l.value
        cur = l.next
    }
    return total
}

fn text(l: Link?) -> Str {
    if l is Link n {
        return "${n.value}:${text(n.next)}"
    }
    return "."
}

fn depth(t: Tree?) -> Int {
    if t is Tree n {
        let l = depth(n.left)
        let r = depth(n.right)
        if l > r {
            return l + 1
        }
        return r + 1
    }
    return 0
}

fn insert(t: Tree?, key: Int) -> Tree {
    if t is Tree n {
        if key < n.key {
            return Tree { key: n.key, left: insert(n.left, key), right: n.right }
        }
        return Tree { key: n.key, left: n.left, right: insert(n.right, key) }
    }
    return Tree { key, left: None, right: None }
}

fn path(f: File) -> Str {
    if f.dir.parent is File up {
        return "${path(up)}/${f.name}"
    }
    return "${f.dir.name}/${f.name}"
}

struct Counter canbe Mut {
    value: Int
    next: Counter?
}

fn bump_counter(c: Mut Counter) {
    c.value = c.value + 1
}

fn attach_counter(c: Mut Counter, value: Int) {
    c.next = Counter { value, next: c.next }
}

fn counter_total(c: Counter) -> Int {
    if c.next is Counter n {
        return c.value + counter_total(n)
    }
    return c.value
}

fn mutate() [Console] {
    let head = Mut Counter { value: 1, next: None }
    attach_counter(head, 2)
    attach_counter(head, 3)
    bump_counter(head)
    println("${counter_total(head)}")
    let moved = Counter { value: 10, next: head }
    println("${counter_total(moved)}")
}

// A spread consumes its source: on Rust the record has a `Drop`, so the fields are copied out.
fn bumped(l: Link) -> Link
=> !l {
    return Link {...l, value: l.value + 1}
}

fn main() [use] {
    use StdConsole()
    mutate()
    println("${sum(chain(5))}")
    let a = chain(3)
    let b = chain(3)
    let c = chain(4)
    println("${a == b} ${a == c}")
    println("${text(a)}")
    let t = insert(insert(insert(insert(None, 5), 2), 8), 1)
    println("${depth(t)}")
    let root = File { name: "x", dir: Dir { name: "r", parent: None } }
    let leaf = File { name: "y", dir: Dir { name: "d", parent: root } }
    println(path(leaf))
    let h = Holder { top: Link { value: 1, next: None } }
    println("${text(h.top)}")
    let big = chain(100000)
    println("${text(bumped(Link { value: 1, next: chain(2) }).next)} ${bumped(Link { value: 1, next: None }).value}")
    println("built")
}
//= stdout
//= 7
//= 17
//= 10
//= true false
//= 2:1:0:.
//= 3
//= r/x/y
//= 1:.
//= 1:0:. 2
//= built
