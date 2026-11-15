// [let-alias] [ast-print] A `ref`/`proj` place alias prints as written: the
// prefix form one space after its word, and a pattern field's word before
// its name, a rename after it. `ref(p) Int` in an annotation keeps its
// touching argument. Parsed only (`print_tests.rs`), never checked.
fn f(parsing: Mut ParsingJson, squad: List<Mut Entity>) {
    let pos = ref parsing.pos
    let at: ref(parsing) Int = ref parsing.pos
    let name = proj parsing.inner.name
    let { str, ref pos: p2, proj label } = parsing
    let { inner: { ref n } } = parsing
    for { ref hp, proj tag } in squad {
        hp++
    }
}
