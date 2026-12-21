// [proj-anchor] Handle parameters anchored at a container parameter —
// `in c` on each — are accepted, and may be mutated in the body: the
// replacement for the removed `canbe` aliasing clause.
struct Entity canbe Mut { hp: Int }

fn fine(c: List<Mut Entity>, one: Mut Entity in c, other: Mut Entity in c) -> None {
    one.hp = one.hp - 1
    other.hp = other.hp + 1
    return None
}

// ===== [type-no-cycle] a struct may not contain itself =====

// [type-no-cycle] The declaration-site diagnostic the recursive-types plan
// owed (defect closed 2026-09-25): a struct that contains itself without
// indirecting is an infinitely large value. Kotlin never noticed (its fields
// are references) and Rust failed downstream with a raw E0072, so this was a
// [backend-never-wrong] hole. Directly, through a non-optional struct field,
// through a union arm that is not an optional, and through an alias.
//~ error[type-no-cycle:contains-itself]
struct Direct { value: Int, next: Direct }

//~ error[type-no-cycle:contains-itself]
struct ViaField { value: Int, inner: Inner }
//~ error[type-no-cycle:contains-itself]
struct Inner { back: ViaField }

// [type-no-cycle-optional] An optional of one payload indirects, so a chain
// may end in `None`: `T?`, `T | None`, and an alias of either.
struct Node { value: Int, next: Node? }
struct UnionNode { value: Int, next: UnionNode | None }
type MaybeAlias = AliasNode | None
struct AliasNode { next: MaybeAlias }
struct Pair { first: Pair?, second: Pair? }

// Mutually recursive through an optional on one side.
struct Dir2 { parent: File2? }
struct File2 { dir: Dir2 }

// An optional of several value arms is one enum a backend cannot box
// at the optional, so it stays refused.
type ManyOrInt = ManyArms | Int
//~ error[type-no-cycle:contains-itself]
struct ManyArms { next: ManyOrInt? }

// An optional inside a tuple, a union arm or a type argument sits inline: only
// a field's own type is an indirection.
//~ error[type-no-cycle:contains-itself]
struct InTuple { p: (InTuple?, Int) }

type IntOrInTail = Int | InTail?
//~ error[type-no-cycle:contains-itself]
struct InTail { v: IntOrInTail }

// A list of optionals indirects through the list.
struct ListOfOpt { xs: List<ListOfOpt?> }

// Every path back must go through an optional: one direct field is enough
// to refuse the struct.
//~ error[type-no-cycle:contains-itself]
struct Mixed { opt: Mixed?, direct: Mixed }

//~ error[type-no-cycle:contains-itself]
struct Branch { left: Tree, right: Tree }
type Tree = Int | Branch

struct Wrapper<T> { value: T }
//~ error[type-no-cycle:contains-itself]
struct Looped { w: Wrapper<Looped> }

// A generic union stores its argument inline in the arm that holds it.
struct Seed { x: Int }
//~ error[type-no-cycle:contains-itself]
struct Outcome { y: Result<Seed, Outcome> }

// [type-no-cycle] …and the shapes that indirect stay legal — which is what
// the diagnostic names as the remedy. A container edge is not a cycle edge,
// including when the recursion runs through *two* modules' worth of
// containers, and a generic whose parameter sits inside a container is fine
// (the precision that a name-based container test got wrong).
struct Kids { value: Int, kids: List<Kids> }

struct Dir { files: List<File> }
struct File { parent: List<Dir> }

struct Bag<T> { items: List<T> }
struct N { b: Bag<N> }

struct Maybe<T> { items: List<T> }
struct Holder { m: Maybe<Holder> }
struct Row { cells: Array<Cell> }
struct Cell { row: Array<Row> }

// [copy-scalar-free] A call handing back a borrowed **copy scalar** borrows
// nothing: `Int in _` *is* `Int` on both backends, which `Ty::qualify`
// already erases from the type — so the value travels like any owned scalar.
// Before this, reading an element out of a `List<Int>` and returning it was
// refused as "a view of `list`", asking for a `copy` neither backend would
// emit. (std's total `first` is the element read handing back a projection.)
fn head(list: NonEmpty List<Int>) -> Int => list {
    return first(list)
}

// [copy-scalar-free] The same read of a *non*-scalar element stays a view:
// the exemption is the scalar's freedom, not a hole in the rule. (The return
// type refuses giving the projection away, once.)
fn head_str(list: NonEmpty List<Str>) -> Str => list {
    //~ error[proj-consume:moved]
    return first(list)
}
