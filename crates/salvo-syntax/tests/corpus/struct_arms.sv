// [union-struct-arm] An arm that declares its payload in place: its tag and the braces of its
// fields (a type declaration's own arm list); a union's body of functions follows the arms.

type JsonParseError = Empty
    | UnexpectedEnd
    | InvalidValue { pos: Int, message: Str } : ToStr<self> by auto, Eq<self> by auto

type Page<T> = Empty | Full { items: List<T>, next: Int = 0 }

type Shapes = Circle { r: Int } | Mut Rect { w: Int, h: Int }

type Tree = Leaf | Node { left: Tree, right: Tree, value: Int }

type Documented = (
    Plain
    | Rich {
        // The text shown.
        text: Str
        // Its weight.
        weight: Int = 1
    }
)

type WithBody = A | B { x: Int } {
    fn x_of(w: WithBody) -> Int {
        return 1
    }
}
