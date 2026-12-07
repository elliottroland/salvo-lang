// [union-derive] `eq`, `hash`, `cmp` and `to_str` from `std.core.auto` for a named union with
// declared tags: the tag first, then the payload by the arm's own function, never the union's
// being stamped. A union with a row holds members only an instance knows, so its functions are
// stamped at an instance, where the row arm is one arm per member.

//--- a_union_of_tags_derives_its_functions
type Shape = Circle Int | Square Int | Gone | Labeled Str : Eq<self> by auto, Hashed<self> by auto, Ordered<self> by auto, ToStr<self> by auto

fn same(a: Shape, b: Shape) [] -> Bool => a, b {
    return a == b
}

fn order(a: Shape, b: Shape) [] -> Bool => a, b {
    return a < b
}

fn digest(a: Shape) [] -> Long => a {
    return hash(a)
}

fn text(a: Shape) [] -> Str => a {
    return "${a}"
}

//--- a_generic_union_of_tags_derives_its_functions
type Either<T> = Left T | Right Str | Nul : Eq<self> by auto, Hashed<self> by auto

fn same(a: Either<Int>, b: Either<Int>) [] -> Bool => a, b {
    return a == b
}

//--- an_arm_without_the_function_is_reported_at_the_stamp
struct Plain { n: Int }
//~ error[call-resolve:no-overload]
type Held = Some2 Plain | Nothing2 : Eq<self> by auto

//--- a_union_with_a_row_is_stamped_at_an_instance
struct ParseError : Eq<self> by auto, Hashed<self> by auto, Ordered<self> by auto { at: Int }
struct HttpError : Eq<self> by auto, Hashed<self> by auto, Ordered<self> by auto { code: Int }
//~ error[union-derive:row-clause]
type Outcome<T, ...E> = Done T | ?Fail ...E : Eq<self> by auto

fn eq(a: Outcome<Int, ParseError | HttpError>, b: Outcome<Int, ParseError | HttpError>) [] -> Bool => a, b by eq@auto
fn hash(value: Outcome<Int, ParseError | HttpError>) [] -> Long => value by hash@auto
fn cmp(a: Outcome<Int, ParseError | HttpError>, b: Outcome<Int, ParseError | HttpError>) [] -> Int => a, b by cmp@auto

fn same(a: Outcome<Int, ParseError | HttpError>, b: Outcome<Int, ParseError | HttpError>) [] -> Bool => a, b {
    return a == b
}

//--- a_named_union_arm_with_only_an_optionals_function_is_ambiguous
// The arm `Json` of `Pair` has no `eq` of its own: `Json?`'s and `Pair`'s both take it, and no
// rule ranks the two (ROADMAP 0cq), so the stamp's call on that arm is refused.
struct Num : Eq<self> by auto { value: Int }
struct Nul {}
type Json = Num | Nul
fn eq(a: Json?, b: Json?) [] -> Bool => a, b { return true }
//~ error[fn-overload-ambiguous:call]
type Pair = Json | Str
fn eq(a: Pair, b: Pair) [] -> Bool => a, b by eq@auto
