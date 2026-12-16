// [union-decl-lines] A declaration's union of up to three arms is on one line,
// a longer one has an arm to a line, whatever the author wrote.
type Result2<T, ...E> = Ok2 T | Err2 ...E

type Small = X1 | Y1 | Z1

type Big = A1 Int
    | B1 Int
    | C1 Int
    | D1 Int

type Wrapped = A2 Int // first
    // before b
    | B2 Int
    | C2 Int // third
    | D2 Int // last

type Marked = A4 Int
    | B4 Int
    ?| C4 Int
    ?| D4 Int
    ?| E4 Int

export type Names = Alpha
    | Beta
    | Gamma
    | Delta

type Commented = X5 Int // c1
    | Y5 Int
    // mid
    | Z5 Int // end

type Ending = X6 | Y6 // end
