// [struct-field-canbe-mut] A field written `Mut T` stays writable inside a
// read-only value, as a `Mut` element does inside a read-only list: through a
// kept parameter, a nested field path, a `for` element of a read-only list,
// a local bound from such a value, and a lambda that captures one. The write
// lands in the caller's value; only the field's own fields are written, so a
// plain field beside it stays read-only.

struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player, name: Str }
struct League { a: Team }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn poke_deep(l: League) -> None {
    l.a.p.hp = 8
}

fn each_team(ts: List<Team>) -> None {
    for t in ts {
        t.p.hp = 5
    }
}

fn rebound(t: Team) -> None {
    let u = t
    u.p.hp = 12
}

fn captured(t: Team) -> None {
    let f = () -> { t.p.hp = 3 }
    f()
}

fn grown(t: Team) -> None {
    let s = Team { p: Mut Player { hp: 1 }, name: "b" }
    let u = s
    u.p.hp = 2
    t.p.hp = s.p.hp
}

fn a_plain_field_beside_it_stays_read_only(t: Team) -> None {
    //~ error[struct-mut:immutable-field-assign]
    t.name = "x"
}
