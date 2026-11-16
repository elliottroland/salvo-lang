// [expr-scope] [ast-print] A `scope` prints as written: its subject after the
// word, its braced body, or its terminal `...` with the rest of the block
// after it; `.name` keeps its dot, and `Idx(.str)` its value argument.

fn scan(parsing: Mut ParsingJson) -> Int {
    scope parsing {
        .pos = 0
        while ++.pos is Idx(.str) {
            .count += 1
        }
        let n = .str
            .size()
        scope .inner {
            .n++
        }
    }
    scope parsing ...
    return .count
}

fn make() -> Json {
    scope Json {
        return .UnexpectedValue { pos: 0 }
    }
}
