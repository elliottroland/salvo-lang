// [type-union-body] [fn-attached] A named union's body, as
// docs/language/Data-and-Types.md "A named union's functions" writes it: its
// fns (a `by` declaration among them) and refinements, after the obligation
// clause. As written, the fns are the body's; the lowering hoists them.

struct Circle : ToStr<self> by auto {
    radius: Int
}

struct Square : ToStr<self> by auto {
    side: Int
}

qualifier Grown<T> for T

export type Shape = Circle | Square : ToStr<self> {
    fn to_str(value: Shape) -> Str by auto

    fn area(shape: Shape in ?root) -> Int {
        return when shape {
            is Circle {
                3 * shape.radius * shape.radius
            }
            is Square {
                shape.side * shape.side
            }
        }
    }

    refn grow(shape: Shape) => shape: +Grown

    fn grow(shape: Shape) [] -> None => shape {}
}

// [union-subset-spelling] A subset of a union written with its arguments or roots.
fn result_ok(r: Result<Int, Str>.Ok) [] -> Int { return 1 }
fn result_ok_int(r: Result<Int, Str>.Ok Int) [] -> Int { return 1 }
fn result_both(r: Result<Int, Str>.(Ok | Err)) [] -> Int { return 1 }
fn result_whole(r: Result<Int, Str>.*) [] -> Int { return 1 }
fn declared_generic<C>(r: Tri<Int, Str, C>.(X | Y)) [] -> Int { return 1 }
fn rooted(xs: List<Str>, t: Text(xs).Plain) [] -> Int { return 1 }

fn main() {}
