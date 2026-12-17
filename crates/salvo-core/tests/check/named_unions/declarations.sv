// [union-decl] Named-union declarations (the named-unions design record, N2b): the
// arms of a declaration that uses a tag, a `?` arm, a row parameter or a unit
// arm are disjoint, a type variable or an arm with no named constructor is
// tagged, and a tag is its arm's name. A declaration that uses none of them
// keeps its claim-only and untagged-variable arms until N5b.

//--- the_declarations_of_the_design_declare_cleanly
// R1 dropped: `?|` is allowed on any arm after the first, `?| Err E` and `?| Err ...E` included.
type Result<T, ...E> = Ok T ?| Err ...E
type Either<T, E> = Ok T ?| Err E
type Read<T, ...E> = Ok T ?| Closed ?| Err ...E
type Option2<T> = Some T ?| None
type Direction = North | South | East | West

//--- tags_are_the_arms_names_and_disjoint_arms_declare
// R4: two arms of one payload type with different tags. R3: one arm.
type Verdict = Good Int | Bad Int
type Code = Code Int
type Wait = Timeout | Done

//--- an_arm_that_is_a_namespaced_type_is_tagged_by_its_last_segment
// [name-dot] `Wire.S` is the arm `S`, and the namespaced struct of that name is
// the same arm.
namespace Wire {
    struct S {
        text: Str
    }
    struct N {
        digits: Str
    }
}
type AttributeValue = Wire.S | Wire.N ?| Absent

//--- a_union_named_like_a_namespace_beside_it_is_refused
// [union-decl-namespace-name] A union whose name is also a namespace's: its arms are tags.
namespace AttributeValue {
    struct S {
        text: Str
    }
}
//~ error[union-decl:namespace-name]
type AttributeValue = AttributeValue.S ?| Absent

//--- a_qualified_spelling_denoting_two_things
namespace Number {
    struct Int {
        x: Int
    }
}
//~ error[union-decl:ambiguous-qualified]
//~ error[union-decl:namespace-name]
type Number = Whole Int | Int

//--- the_claim_only_pair_is_an_error_beside_a_tag
//~ error[union-decl:claim-only-arms]
type Text = Item Int | NonEmpty Str | Str

//--- a_claim_only_pair_is_an_error_in_a_declaration_without_tags
//~ error[union-decl:claim-only-arms]
type Plain = NonEmpty Str | Str

//--- a_type_variable_arm_is_an_error_in_a_declaration_without_tags
//~ error[union-decl:untagged-variable]
type Anon<T> = T | Str

//--- a_type_variable_arm_needs_a_tag_beside_a_tag
//~ error[union-decl:untagged-variable]
type Loose<T> = Left Int | T
type Tight<T, S> = Left T | Right S

//--- two_arms_with_one_written_tag
//~ error[union-decl:duplicate-tag]
type Twice = Hold Int | Hold Str

//--- a_recursive_union_declares
type Expr = Num Int | Add (Expr, Expr) | Wrap Expr?
type Tree<T> = Leaf T | Node (Tree<T>, Tree<T>)
type Doc = Block List<Doc>
type Chain = Link (Int, Chain?)

//--- a_recursive_union_with_no_base_case
// [union-recursive] Every arm holds the union: no value of it can be built.
//~ error[union-decl:no-base]
type Loop = Here Loop | There (Int, Loop)

//--- a_recursive_union_at_other_arguments
// [union-recursive] Each level would be a new type.
//~ error[union-decl:non-regular]
type Grow<T> = Base T | Deeper Grow<List<T>>

//--- row_parameter_placement
// R2: the last parameter, at most one (`union-row:param-position`, N1).
type Last<T, ...E> = Ok T ?| Err ...E
//~ error[union-row:param-position]
type First<...E, T> = Ok T ?| Err ...E
//~ error[union-row:param-position]
type Two<T, ...E, ...F> = Ok T ?| Err ...E

//--- r5_the_outermost_constructor_is_the_tag
type Lists = Mark Int | List<Int> | Array<Str>
//~ error[union-decl:duplicate-tag]
type Colliding = Mark Int | List<Int> | List<Str>

//--- r5_an_arm_with_no_named_constructor_is_tagged
//~ error[union-decl:untagged-arm]
type Pairs = Mark Int | (Int, Int)
type Tagged = Mark Int | Pair (Int, Int) | Call (() -> Int)
//~ error[union-decl:untagged-arm]
type Callable = Mark Int | () -> Int

//--- r5_a_projection_arm_is_tagged
//~ error[union-decl:untagged-arm]
type Viewed = Mark Int | Str in xs

//--- r5_a_generic_alias_is_its_body
type Id<T> = T
type Items<T> = List<T>
type Fine = Mark Int | Id<Str> | Items<Int>
//~ error[union-decl:duplicate-tag]
type Collides = Mark Int | Id<Str> | Str

//--- r5_an_alias_is_transparent
type Callback = () -> Int
type Names = List<Str>
//~ error[union-decl:untagged-arm]
type ByAlias = Mark Int | Callback
//~ error[union-decl:duplicate-tag]
type AliasAndList = Mark Int | Names | List<Int>
type Aliased = Mark Int | Names

//--- r5_an_optional_arm_is_an_option
type OneOptional = Mark Int | Str?
//~ error[union-decl:duplicate-tag]
type TwoOptionals = Mark Int | Int? | Str?

//--- an_unmarked_declaration_with_a_provenance_name_is_old
// Without a tag of its own, a `?` arm or a row, `Ok` and `Err` stay claims.
type Old = Result<Int, Str>

//--- a_name_every_arm_already_means_keeps_the_declaration_old
// `Never` and `Any` are types, not payload-less tags: the declaration is
// untouched and its uses stay legal.
type Gone = Never | Int
type Open = Any | Int

fn use_gone(x: Gone, y: Open) -> Int {
    return 1
}

//--- a_tag_named_like_a_type_is_the_tag_in_its_declaration
// [union-tag-scope] `Bool Bool` declares the tag `Bool` over a `Bool`, though the type is in
// scope; recursion through a container does not change that.
type Attr = S Str | Bool Bool | Null Bool | L List<Attr>

fn flag(b: Bool) [] -> Attr {
    return Attr.Bool b
}

fn none() [] -> Attr {
    return Attr.Null true
}

fn read(a: Attr) [] -> Int => a {
    return when a {
        is S { 1 }
        is Attr.Bool { 2 }
        is Attr.Null { 3 }
        is L a_l { size(a_l) }
    }
}

//--- two_unions_that_hold_each_other_are_refused
// [union-recursive] A union holds only itself: a cycle of two declarations has no finite row.
struct Leaf { n: Int }
//~ error[union-decl:mutual-recursion]
type Tree = Node Forest | Tip Leaf
//~ error[union-decl:mutual-recursion]
//~ error[union-decl:not-yet]
type Forest = Many List<Tree> | Empty

//--- a_cycle_through_an_alias_is_refused_too
struct Leaf { n: Int }
type Ts = List<Tree>
//~ error[union-decl:mutual-recursion]
//~ error[union-decl:not-yet]
type Tree = Node Forest | Tip Leaf
//~ error[union-decl:mutual-recursion]
type Forest = Many Ts | Empty

//--- a_struct_between_two_unions_breaks_the_cycle
struct Leaf { n: Int }
type Tree = Node Wrap | Tip Leaf
struct Wrap { f: Forest }
type Forest = Many List<Tree> | Empty
