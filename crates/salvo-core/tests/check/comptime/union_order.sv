// [comptime-union-order] A stamp sees a union in the order it is spelled, so
// a stamped declaration that spells the union twice must spell the same arms
// in the same order each time: a parameter or the return type spelled
// otherwise is refused, naming both spellings. A named union and its arms
// written out in its order are one spelling; a named union among the arms of
// another is one arm, spelled by its name.
struct Manual : Ordered<self> by auto/ { note: Str }
struct Imported : Ordered<self> by auto/ { feed: Str }
struct Extra : Ordered<self> by auto/ { x: Int }
type Source = Manual | Imported : Ordered<self> by auto/
type Wide = Source | Extra

fn same(a: Source.(Manual | Imported), b: Source.(Manual | Imported)) [] -> Int => a, b by auto/cmp
fn named_and_written(a: Source, b: Source.(Manual | Imported)) [] -> Int => a, b by auto/cmp
fn nested(a: Wide, b: Wide.(Source | Extra)) [] -> Int => a, b by auto/cmp

//~ error[fn-by:union-order]
fn swapped(a: Source.(Manual | Imported), b: Source.(Imported | Manual)) [] -> Int => a, b by auto/cmp
//~ error[fn-by:union-order]
fn other_arms(a: Source.(Manual | Imported), b: Manual | Extra) [] -> Int => a, b by auto/cmp
//~ error[fn-by:union-order]
fn named_swapped(a: Source, b: Source.(Imported | Manual)) [] -> Int => a, b by auto/cmp

comptime fn pick<T is Union>(a: T, b: T) [] -> T => !a, !b {
    return a
}

fn picked(a: Source.(Manual | Imported), b: Source.(Manual | Imported)) [] -> Source.(Manual | Imported) => !a, !b by pick
//~ error[fn-by:union-order]
fn picked_swapped(a: Source.(Manual | Imported), b: Source.(Manual | Imported)) [] -> Source.(Imported | Manual) => !a, !b by pick

// A union the template's `T` does not stand for is compared as any other
// type: written otherwise, it is the parameter's type that is wrong.
comptime fn tagged<T is Union>(value: T, extra: Int | Str) [] -> Int => value, extra {
    return 0
}

fn tag_ok(value: Source, extra: Int | Str) [] -> Int => value, extra by tagged
//~ error[fn-by:param-type]
fn tag_swapped(value: Source, extra: Str | Int) [] -> Int => value, extra by tagged

type IntOrStr = Int | Str
type ManualOrExtra = Manual | Extra
