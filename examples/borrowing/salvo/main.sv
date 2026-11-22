// Borrowing, without references: a *projection* (`proj(c) T`) is a view of a
// place inside a value `c` someone else owns. It is read-only unless its
// element type carries `Mut`, and then it is a **handle**: a write through it
// changes the place. Two handles that name the same container are what a
// function says when two of its parameters may be the same object.
//
// Salvo has no `&`, no `&mut`, no lifetimes. What it has is one qualifier,
// `proj`, and three answers to the question Rust answers with a single rule
// ("a mutable borrow excludes all others"): say nothing and hold one handle
// at a time, *prove* two handles apart, or *name the container* they share,
// so that they may coincide.
//
// Several shapes below are ones the natural Rust translation does not compile
// at all; they are marked `Rust: E0499` / `Rust: E0502` and the README has the
// rustc output for each. They run here because the Rust backend renders a
// mutable handle as a **position** (a container plus an index, re-materialized
// at each use) rather than as a reference.

// The subject: a fighter, mutable in place.
struct Fighter canbe Mut {
    // Who it is.
    name: Str
    // What it has left.
    hp: Int
    // What it can spend.
    energy: Int
}

// ===== 1. a read projection =====

// Searches a roster and lends back what it found. The result type says what
// the value *is*: `proj(roster) Fighter` — the element itself, borrowed from
// the parameter. Nothing is copied, and the caller's list keeps owning it.
//
// `return roster` would be a different sentence: returning a parameter *moves*
// it, because a return value is owned by the caller. A projection is how you
// hand back access without handing over ownership.
fn named(roster: List<Fighter>, name: Str) -> (proj(roster) Fighter)? => roster, name {
    for f in roster {
        if f.name == name {
            return f
        }
    }
    return None
}

// A **view**: an owned struct that holds a borrow. The struct declares *that*
// it projects (`roster: proj List<Fighter>`), each literal says *what*. It is
// an ordinary value — mutable in place, movable, storable — except that it may
// not outlive what it borrows, which the compiler tracks without anything
// being written on `window` below.
struct Window(r) canbe Mut {
    // The roster this window looks into.
    roster: proj(r) List<Fighter>
    // Where it is looking.
    at: Int
}

fn window(roster: List<Fighter>) -> Mut Window(roster) => roster {
    return Mut Window { roster: roster, at: 0 }
}

// The window lends on: the element is a projection of `w`, which projects the
// roster. Two links, one borrow — and `peek` needs no `Mut`, since reading
// through a view is not a mutation of it.
fn peek(w: Window(?r)) -> (proj(w) Fighter)? => w {
    return get(w.roster, w.at)
}

// ===== 2. a writable projection is a handle =====

// `Mut` on a parameter of a struct type is permission to change it in place.
// The call site supplies a handle; `heal` never learns where it came from.
fn heal(f: Mut Fighter) -> None => f: Mut {
    f.hp = f.hp + 10
    return None
}

// A lender of your own: `-> proj(squad) Mut Fighter` says the result is a
// handle into `squad`. The shape to look at in the generated Rust: the loop
// becomes an indexed one and the found *position* travels out
// (`wounded(squad: &Vec<Fighter>) -> Option<usize>`), so no reference
// outlives the search.
fn wounded(squad: List<Mut Fighter>) -> (proj(squad) Mut Fighter)? {
    for f in squad {
        if f.hp < 10 {
            return f
        }
    }
    return None
}

// A *generic* lender. `fns Get<C, L, T>` is std's bundle for
// position-based code — one function turning a container and a position into
// the element's projection — so this function is generic over what a position
// even is, while the caller, which knows the shape, fills `get` in.
//
// In the generated Rust the implicit is a **locator** closure
// (`&mut dyn FnMut(&Vec<Fighter>, &L) -> Option<usize>`): position data
// crosses the boundary and the handle is materialized on the other side, so
// nothing borrows across the call.
fn rally_at<L>(squad: List<Mut Fighter>, l: L, ?Get<List<Mut Fighter>, L, Mut Fighter>) -> None {
    heal(get(squad, l) ?: unreachable!())
    return None
}

// ===== 3. two handles, proven apart =====

// An ordinary two-handle function: it says it mutates both, and says nothing
// about them coinciding — so every caller owes a proof that they do not.
fn duel(a: Mut Fighter, d: Mut Fighter) -> None => a: Mut, d: Mut {
    a.hp = a.hp - 1
    d.hp = d.hp - 2
    return None
}

// ===== 4. handles that share a container =====

// `proj(c)` on a parameter is the other answer: `a` and `d` are both handles
// into `c`, so this function *means* to accept two handles that might be one
// element — no caller needs a proof, and the self-strike case is legal. The
// container is a parameter like any other, and the caller must hand in
// handles located in the very container it passes as `c`.
//
// Rust: E0499. Two `&mut` into one container cannot coexist whether they
// alias or not, and no signature can say "these may be the same" — a Rust
// programmer writes the `i == j` case as a second function. The Rust backend
// renders `strike` as the container once plus a position per handle, so the
// aliasing is *exact*: both positions index the same storage.
fn strike(c: List<Mut Fighter>, a: proj(c) Mut Fighter, d: proj(c) Mut Fighter) -> None {
    a.energy = a.energy - 1
    d.hp = d.hp - 2
    return None
}

// A squad, so a handle's container can be a field.
struct Squad canbe Mut {
    // What it fights under.
    banner: Str
    // Who is in it.
    members: List<Mut Fighter>
}

// Any number of handles may name one container — one `proj(members)` per
// parameter, not one relation per pair. At the call the container is a field
// path, `team.members`, and the handles travel *beside the container they
// came from*.
fn rotate(members: List<Mut Fighter>, from: proj(members) Mut Fighter, to: proj(members) Mut Fighter) -> None {
    from.energy = from.energy - 1
    to.energy = to.energy + 1
    return None
}

// ===== 5. which field a call touches =====

struct Camp canbe Mut {
    // What the camp has.
    supplies: Int
    // What it flies.
    banners: Mut List<Str>
}

// `=> camp.supplies: Mut` narrows the mutation event to one field, so a handle
// into a *different* field survives the call. Written `=> camp: Mut` it would
// mean "mutated somewhere", and everything derived from `camp` would fall.
// Where nothing is written the field set is inferred from the body — the
// precision is the default, not a reward for annotating.
fn spend(camp: Mut Camp, n: Int) -> None => camp.supplies: Mut, n {
    camp.supplies = camp.supplies - n
    return None
}

// A **contents** mutation of the other field: the list grows, but it is still
// the same list, so a handle to it keeps working and sees the change. The
// other half of the distinction is `=> !camp.banners`, which says the field is
// *replaced* — storage identity destroyed, every handle to it gone.
fn hoist(camp: Mut Camp, banner: Str) -> None => camp.banners: Mut, !banner {
    add(camp.banners, banner)
    return None
}

fn main() [use] {
    use StdConsole()

    // ----- 1. read projections -----

    let roster: List<Fighter> = List(
        Fighter { name: "Ada", hp: 30, energy: 4 },
        Fighter { name: "Bo", hp: 8, energy: 9 }
    )

    // A borrow of the element, read in place. Zero copies so far.
    let ada = named(roster, "Ada") ?: unreachable!()
    println("1. found ${ada.name}, hp ${ada.hp}")

    // A projection may be read anywhere, but *moving* one needs `copy` —
    // `add` takes ownership of its element, so `add(names, ada.name)` is an
    // error naming the remedy. The copy is written, which is the whole
    // principle: a copy never happens without the program asking for one.
    let names: Mut List<Str> = Mut List()
    add(names, copy(ada.name))
    println("1. copied out ${to_str(names)}")

    // A view holds its borrow across statements, and lends on from there.
    let w = window(roster)
    w.at = 1
    println("1. window at ${w.at}: ${(peek(w) ?: unreachable!()).name}")

    // `filter` answers `Mut List<proj Fighter>` — a list *of borrows*,
    // holding a borrow of the pass it walked. Nothing was copied to build it.
    let pass = iter(roster)
    let standing = filter(pass, (f: Fighter) -> {
        return f.hp > 10
    })
    println("1. ${size(standing)} of ${size(roster)} still standing")

    // ----- 2. handles -----

    // Two different permissions, and only the second lends handles:
    //   `Mut List<T>` — a mutable *container* (add, remove, swap)
    //   `List<Mut T>` — mutable *elements*, fixed shape
    let bench: Mut List<Fighter> = Mut List(Fighter { name: "Cy", hp: 12, energy: 2 })
    add(bench, Fighter { name: "Dee", hp: 6, energy: 7 })
    println("2. bench ${size(bench)}, front ${(get(bench, 0) ?: unreachable!()).name} (a reading, not a handle)")

    let squad: List<Mut Fighter> = List(
        Mut Fighter { name: "Ada", hp: 30, energy: 4 },
        Mut Fighter { name: "Bo", hp: 8, energy: 9 }
    )

    // A handle, bound and then held across a *read* of the container it
    // points into — a read cannot invalidate a handle, so both are live.
    //
    // Rust: E0502. A bound `&mut squad[0]` forbids the `size(squad)` between
    // the two writes; the position rendering is what lets rustc agree.
    let boss = get(squad, 0) ?: unreachable!()
    boss.hp = boss.hp + 1
    let n = size(squad)
    boss.hp = boss.hp + n
    println("2. ${(get(squad, 0) ?: unreachable!()).name} at ${(get(squad, 0) ?: unreachable!()).hp} after a read in the middle")

    // A search that lends what it found, mutated through where it is located.
    heal(wounded(squad) ?: unreachable!())

    // The same, through a caller-supplied accessor: `get` comes from the
    // `Get` bundle, and `1` is what a position happens to be for a list.
    rally_at(squad, 1)
    println("2. after the searches: ${(get(squad, 0) ?: unreachable!()).hp} ${(get(squad, 1) ?: unreachable!()).hp}")

    // ----- 3. two handles at once -----

    let i = 0
    let j = 1

    // Say nothing and one handle lives at a time: `get(squad, i)` and
    // `get(squad, j)` may be the same element for all the compiler knows, so
    // a write through one ends the other. `Disjoint` is the proof — `d` is a
    // different element from `a` — and with it the two handles coexist, a
    // write through one leaves the other standing, and one call may take
    // both.
    //
    // Rust: E0499, and the remedy rustc suggests is `split_at_mut` — which is
    // exactly what this lowers to.
    let a = get(squad, i) ?: unreachable!()
    let d = get(squad, j) ?: unreachable!()
    if d is Disjoint(a) {
        a.hp = a.hp + 1
        d.hp = d.hp + 1
        duel(a, d)
        a.energy = a.energy + 100
        d.energy = d.energy + 200
    }

    // std wraps the one-handle shape so a caller writes neither the handle
    // nor the claim. It preserves `Idx`, so the reads after it stay total —
    // an in-place write moves no boundary.
    if i is Idx(squad) {
        if j is Idx(squad) {
            update(squad, i, (f: Mut Fighter) -> {
                f.energy = f.energy + 1
            })
            println("3. ${get(squad, i).energy} ${get(squad, j).energy} (total reads: `Idx` survived)")
        }
    }

    // ----- 4. handles that share a container -----

    // No proof anywhere, and none needed: `strike` names the container.
    strike(squad, get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())
    // …including the case `proj(c)` exists for: one fighter, both roles,
    // spending its own energy on itself.
    strike(squad, get(squad, i) ?: unreachable!(), get(squad, i) ?: unreachable!())
    println("4. ${(get(squad, 0) ?: unreachable!()).hp} hp / ${(get(squad, 0) ?: unreachable!()).energy} energy after striking itself")

    // The container travels with its own elements: one `&mut` of the
    // members in the generated Rust, and a position each.
    let team = Mut Squad { banner: "Red", members: List(
        Mut Fighter { name: "Cy", hp: 12, energy: 2 },
        Mut Fighter { name: "Dee", hp: 6, energy: 7 }
    ) }
    rotate(team.members, get(team.members, i) ?: unreachable!(), get(team.members, j) ?: unreachable!())
    println("4. ${team.banner}: ${(get(team.members, 0) ?: unreachable!()).energy} ${(get(team.members, 1) ?: unreachable!()).energy}")

    // ----- 5. field granularity -----

    let camp = Mut Camp { supplies: 10, banners: Mut List("red") }

    // A handle into one field, held across a call that mutates another.
    //
    // Rust: E0502. `spend` takes the whole struct `&mut`, so a live borrow of
    // `camp.banners` conflicts with it — field-level borrow splitting does not
    // cross a function boundary. Here the clause says where the write lands,
    // and the handle survives because the field it names was untouched.
    let banners = camp.banners
    spend(camp, 3)

    // …and it is still the same list, so a contents mutation through the
    // struct is visible through the handle.
    hoist(camp, "blue")
    println("5. supplies ${camp.supplies}, banners ${to_str(banners)}")
}
