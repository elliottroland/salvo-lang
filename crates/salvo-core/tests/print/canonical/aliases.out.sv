// [alias] [ast-print] An `alias` prints as written: the braced form with a
// space inside its braces, a renamed entry as `field: name`, and the single
// form as a name and its place.

fn scan(parsing: Mut ParsingJson) -> Int {
    alias { str, pos: at } = parsing
    alias count = parsing.count
    while ++at is Idx(str) {
        ++count
    }
    alias { n } = parsing.inner
    return n
}
