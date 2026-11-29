// [proj-query] [proj-assert] Asking for a value's roots, and asserting the
// live ones, as docs/language/Projections.md "Testing projections" writes
// them.

struct Player canbe Mut { name: Str, hp: Int }

fn hurt(squad: Mut List<Mut Player>) -> None {
    let p = get(squad, 0) ?: return
    proj?(p)
    proj!(p: squad)
    add(squad, Mut Player { name: "Cy", hp: 1 })
    proj?(p.name)
    proj!(p: None)
    let pair = (p, squad)
    proj!(pair.0: squad hurt)
    let _shown = proj?(squad)
}

fn main() {}
