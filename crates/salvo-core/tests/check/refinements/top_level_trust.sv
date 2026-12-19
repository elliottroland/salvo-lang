// [qual-refn-scope] [qual-refn-type] A top-level `refn` has no written owner.
// It is legal in the file that declares the type of the parameter it states
// something about, or the qualifier whose claim it states, and it goes
// through the predicates a refinement in that declaration's body does. A
// refinement applies wherever its qualifier is in scope.

//--- beside the type it is about, for a claim a type's author is trusted with
export struct Stack<T> canbe Mut {
    items: Mut List<T>
}

export fn push<T>(s: Mut Stack<T>, value: T) [] -> None => s: Mut, !value {
    s.items.add(value)
}

refn push<T>(s: Mut Stack<T>, value: T) => s: +NonEmpty

fn needs_some<T>(s: NonEmpty Stack<T>) [] -> Int => s {
    return 1
}

fn main() [use] {
    let s = Mut Stack<Int> { items: Mut List() }
    push(s, 1)
    let _n = needs_some(s)
}

//--- the same refinement written in the type's body states the same
export struct Stack<T> canbe Mut {
    items: Mut List<T>

    refn push(s: Mut Stack<T>, value: T) => s: +NonEmpty
}

export fn push<T>(s: Mut Stack<T>, value: T) [] -> None => s: Mut, !value {
    s.items.add(value)
}

fn needs_some<T>(s: NonEmpty Stack<T>) [] -> Int => s {
    return 1
}

fn main() [use] {
    let s = Mut Stack<Int> { items: Mut List() }
    push(s, 1)
    let _n = needs_some(s)
}

//--- the same refinement in another file is refused
// FILE: stack.sv
export struct Stack<T> canbe Mut {
    items: Mut List<T>
}

export fn push<T>(s: Mut Stack<T>, value: T) [] -> None => s: Mut, !value {
    s.items.add(value)
}
// FILE: main.sv
import stack.Stack
import stack.push

//~ error[qual-refn-scope:top-level-refn]
refn push<T>(s: Mut Stack<T>, value: T) => s: +NonEmpty

//--- another file that declares some other type reads it as that type's
// FILE: stack.sv
export struct Stack<T> canbe Mut {
    items: Mut List<T>
}

export fn push<T>(s: Mut Stack<T>, value: T) [] -> None => s: Mut, !value {
    s.items.add(value)
}
// FILE: main.sv
import stack.Stack
import stack.push

struct Other {
    n: Int
}

//~ error[qual-refn-type:other-subject]
refn push<T>(s: Mut Stack<T>, value: T) => s: +NonEmpty

//--- a type declared here cannot establish a claim declared elsewhere about another type
// FILE: q.sv
export qualifier Filled<T> for List<T> {
    fn qualifies(list: List<T>) -> Bool {
        return list.size() > 0
    }
}
// FILE: main.sv
import q.Filled

struct Box<T> canbe Mut {
    value: T
}

fn put<T>(b: Mut Box<T>, value: T) [] -> None => b: Mut, !value {
    b.value = value
}

//~ error[qual-refn-type:foreign-qualifier]
refn put<T>(b: Mut Box<T>, value: T) => b: +Filled

//--- nor state something about a parameter of a type declared elsewhere
struct Box<T> {
    value: T
}

//~ error[qual-refn-type:other-subject]
refn add<T>(list: Mut List<T>, elem: T) => list: +NonEmpty

//--- the file that declares the qualifier states its claim about a foreign type
// FILE: store.sv
export struct Store<T> canbe Mut {
    value: T
}

export fn push<T>(s: Mut Store<T>, value: T) [] -> None => s: Mut, !value {
    s.value = value
}
// FILE: main.sv
import store.Store
import store.push

qualifier Stocked<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

refn push<T>(s: Mut Store<T>, value: T) => s: +Stocked

fn needs_stocked<T>(s: Stocked Store<T>) [] -> Int => s {
    return 1
}

fn main() [use] {
    let s = Mut Store<Int> { value: 0 }
    push(s, 1)
    let _n = needs_stocked(s)
}

//--- a qualifier declared elsewhere is not stated here
// FILE: store.sv
export struct Store<T> canbe Mut {
    value: T
}

export fn push<T>(s: Mut Store<T>, value: T) [] -> None => s: Mut, !value {
    s.value = value
}

export qualifier Stocked<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}
// FILE: main.sv
import store.Store
import store.Stocked
import store.push

//~ error[qual-refn-scope:top-level-refn]
refn push<T>(s: Mut Store<T>, value: T) => s: +Stocked

//--- a dotted target narrows the functions it refines
struct Bag canbe Mut {
    n: Int
}

struct Sack {
    n: Int
}

fn Bag.put(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

fn Sack.put(b: Mut Bag, n: Int) [] -> None => b: Mut {
    b.n = n
}

qualifier Full for Bag {
    fn qualifies(b: Bag) -> Bool {
        return b.n > 0
    }
}

refn Bag.put(b: Mut Bag, n: Int) => b: +Full

fn take(b: Full Bag) [] -> Int {
    return b.n
}

fn named(b: Mut Bag) [] -> Int {
    Bag.put(b, 1)
    return take(b)
}

fn other_namespace(b: Mut Bag) [] -> Int {
    Sack.put(b, 1)
    //~ error[call-resolve:no-overload]
    return take(b)
}

//--- a refinement applies where its qualifier is in scope
// FILE: lib.sv
export struct Store<T> canbe Mut {
    value: T
}

export fn push<T>(s: Mut Store<T>, value: T) [] -> None => s: Mut, !value {
    s.value = value
}

export qualifier Stocked<T> for Store<T> {
    fn qualifies(s: Store<T>) -> Bool {
        return true
    }
}

export fn needs_stocked<T>(s: Stocked Store<T>) [] -> Int => s {
    return 1
}

refn push<T>(s: Mut Store<T>, value: T) => s: +Stocked
// FILE: with_claim.sv
import lib.Store
import lib.Stocked
import lib.push
import lib.needs_stocked

fn run(s: Mut Store<Int>) [] -> Int {
    push(s, 1)
    return needs_stocked(s)
}
// FILE: without_claim.sv
import lib.Store
import lib.push
import lib.needs_stocked

fn run(s: Mut Store<Int>) [] -> Int {
    push(s, 1)
    //~ error[call-resolve:no-overload]
    return needs_stocked(s)
}

//--- a response clause is held to the same trust
// FILE: stack.sv
export struct Stack<T> canbe Mut {
    items: Mut List<T>
}

export fn is_empty<T>(s: Stack<T>) [] -> Bool {
    return s.items.size() == 0
}
// FILE: main.sv
import stack.Stack
import stack.is_empty

struct Other {
    n: Int
}

//~ error[qual-refn-type:other-subject]
refn is_empty<T>(s: Stack<T>) -> s !is NonEmpty

//--- a response clause beside the type it is about is accepted
export struct Stack<T> canbe Mut {
    items: Mut List<T>
}

export fn is_empty<T>(s: Stack<T>) [] -> Bool {
    return s.items.size() == 0
}

refn is_empty<T>(s: Stack<T>) -> s !is NonEmpty
