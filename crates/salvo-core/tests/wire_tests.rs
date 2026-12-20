//! [actor-protocol-hash] An actor protocol's canonical hash is a property of
//! its shape, not its names: a table (`Checked::protocol_hashes`), so these
//! stay Rust tests, over the real std (`salvo_testkit::front`). What may cross
//! a machine — [net-wire-format] [net-noremote], the diagnostics — is
//! `tests/check/wire/` (TESTS.md T1).

/// The protocol hash of `effect` (its key) in `files`, which must check clean.
fn hash_of(files: &[(&str, &str)], effect: &str) -> String {
    let checked = salvo_testkit::front::check(files);
    let errs = checked.errors();
    assert!(errs.is_empty(), "expected no errors, got {errs:?}");
    checked.checked.protocol_hashes.get(effect).unwrap_or_else(|| panic!("no hash for `{effect}`")).clone()
}

/// [actor-protocol-hash] [decl-id] A protocol's hash does not depend on an unrelated
/// type named like its type parameter: std's `ActorGroup<E>`'s `E` is the
/// parameter whether or not the program declares a `struct E` (found by the
/// A1 differential, which saw `ActorGroup`'s hash change with one). Over the
/// the warm std is checked once, without the program, so the same shape is
/// also checked across two of the program's own modules: a generic effect in
/// `grp`, a `struct E` in `main`.
#[test]
fn a_type_named_like_a_type_parameter_leaves_the_hash_alone() {
    let std_group = |main: &str| hash_of(&[("main.sv", main)], "ActorGroup");
    assert_eq!(std_group(""), std_group("struct E { hp: Int }\n"), "the parameter, not the struct");

    let grp = "export actor effect Grp<E> {\n    send fn join(member: eff[E]) => !member\n}\n";
    let key = salvo_core::typekey::keyed("Grp", "grp");
    let own_group = |main: &str| hash_of(&[("grp.sv", grp), ("main.sv", main)], key);
    assert_eq!(
        own_group("import grp/\n"),
        own_group("import grp/\n\nstruct E { hp: Int }\n"),
        "the parameter, not the struct"
    );
    // ROADMAP 0ab: and in the effect's own file, where the written name
    // resolves to the file's `struct E`.
    let boxed = "actor effect Holder<E> {\n    send fn put(to: eff[E]) => !to\n}\n";
    let holder = salvo_core::typekey::keyed("Holder", "main");
    let own_file = |extra: &str| hash_of(&[("main.sv", &format!("{extra}{boxed}"))], &holder);
    assert_eq!(own_file(""), own_file("struct E { hp: Int }\n"), "the parameter, not the struct");
}

/// [actor-protocol-hash] The hash is over the protocol's *shape*: a struct renamed
/// hashes the same (names are not in the canonical form), a field reordered
/// does not (the encoding is positional), and a member added does not.
#[test]
fn protocol_hash_follows_shape_not_names() {
    // [decl-id] A user declaration's key names its module.
    let ledger = |src: &str| hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Ledger", "main"));
    let base = ledger(
        "struct Entry { who: Str, amount: Long }\n\
         actor effect Ledger { send fn record(e: Entry) => !e\n send fn close() }\n",
    );
    let renamed = ledger(
        "struct Row { who: Str, amount: Long }\n\
         actor effect Ledger { send fn record(e: Row) => !e\n send fn close() }\n",
    );
    let reordered = ledger(
        "struct Entry { amount: Long, who: Str }\n\
         actor effect Ledger { send fn record(e: Entry) => !e\n send fn close() }\n",
    );
    let grown = ledger(
        "struct Entry { who: Str, amount: Long }\n\
         actor effect Ledger { send fn record(e: Entry) => !e\n send fn close()\n send fn audit() }\n",
    );
    assert_eq!(base.len(), 16, "sixteen hex digits: {base}");
    assert_eq!(base, renamed, "a renamed struct is the same protocol");
    assert_ne!(base, reordered, "a reordered field is a different protocol");
    assert_ne!(base, grown, "a new member is a different protocol");
    // And the constant is stable across runs and machines: FNV-1a 64 over a
    // fixed canonical string.
    assert_eq!(
        salvo_core::protocol_hash("close();record({Str,Long});"),
        base,
        "the canonical form is `member(types);` by member name, with structs expanded"
    );
}

/// [actor-protocol-hash] [union-wire] A union in an actor message is part of the
/// protocol by what the wire names: a tag, or a member's key. The order of the arms
/// and the name of the union are not on the wire, so they are not in the hash.
#[test]
fn a_union_in_a_message_is_hashed_by_arm_name() {
    let ledger = |src: &str| hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Ledger", "main"));
    let with = |param: &str, decls: &str| ledger(&format!("{decls}actor effect Ledger {{ send fn record(e: {param}) => !e\n send fn close() }}\n"));
    let tagged = with("Either", "type Either = Left Int | Right Str\n");
    let flipped = with("Flipped", "type Flipped = Right Str | Left Int\n");
    let renamed = with("Other2", "type Other2 = Left Int | Right Str\n");
    let retagged = with("Retagged", "type Retagged = First Int | Second Str\n");
    let repaid = with("Wider", "type Wider = Left Int | Right Long\n");
    assert_eq!(tagged, flipped, "the arm order is not on the wire");
    assert_eq!(tagged, renamed, "the union's own name is not on the wire");
    assert_ne!(tagged, retagged, "a tag is on the wire");
    assert_ne!(tagged, repaid, "a payload type is on the wire");
}

/// [actor-protocol-hash] [union-wire] A message is named by its member, so the order the
/// members are declared in is not part of the protocol.
#[test]
fn members_are_named_so_their_order_is_not_the_protocol() {
    let ledger = |src: &str| hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Ledger", "main"));
    let ab = ledger("actor effect Ledger { send fn a(x: Int) => !x\n send fn b(y: Str) => !y }\n");
    let ba = ledger("actor effect Ledger { send fn b(y: Str) => !y\n send fn a(x: Int) => !x }\n");
    assert_eq!(ab, ba, "members are named on the wire");
}

/// [actor-protocol-hash] [union-wire] A subset is the arms it holds: the ceiling's other arms, and the
/// order it lists them in, are not what the decoder accepts.
#[test]
fn a_subset_is_hashed_as_the_arms_it_holds() {
    let ledger = |src: &str| hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Ledger", "main"));
    let decls = "struct Ping { n: Int }\nstruct Pong { n: Int }\nstruct Done { n: Int }\n";
    let with = |ceiling: &str, param: &str| ledger(&format!("{decls}type Event = {ceiling}\nactor effect Ledger {{ send fn put(e: {param}) => !e }}\n"));
    let subset = with("Ping | Pong | Done", "Ping | Pong");
    let narrower = with("Ping | Pong | Done", "Ping");
    let other_ceiling = with("Ping | Done | Pong", "Ping | Pong");
    assert_ne!(subset, narrower, "a subset is the arms it holds");
    assert_eq!(subset, other_ceiling, "the ceiling's other arms and their order are not what is accepted");
}

/// [actor-protocol-hash] [union-wire] [union-claim-arm] A message field of a union whose arms carry
/// provenance claims is hashed as that union: the written set it holds hashes the same.
#[test]
fn a_claimed_union_field_is_its_declaration_on_the_wire() {
    let ledger = |src: &str| hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Ledger", "main"));
    let decls = "provenance qualifier Good<T> for T\nprovenance qualifier Bad<T> for T\ntype Verdict = Good Int | Bad Str\n";
    let with = |param: &str| ledger(&format!("{decls}actor effect Ledger {{ send fn put(v: {param}) => !v }}\n"));
    let named = with("Verdict");
    eprintln!("claimed union protocol hash: {named}");
    assert_eq!(named, with("Good Int | Bad Str"), "the written set is the declaration");
}

/// [actor-protocol-hash] [actor-message] A protocol that carries another's messages hashes their
/// arms, as the checker types `message[E]`: a member added to `Inventory` changes `Relay`'s hash. A set of
/// several protocols is one member per protocol, each the arms of that protocol.
#[test]
fn a_message_set_in_a_protocol_hashes_its_arms() {
    let relay = |restock: &str| {
        let src = format!("actor effect Inventory {{\n    send fn restock({restock})\n    send fn clear()\n}}\n\nactor effect Payments {{\n    send fn charge(cents: Long)\n}}\n\nactor effect Relay {{\n    send fn pass(m: message[Inventory, Payments]) => !m\n    send fn one(m: message[Inventory]) => !m\n}}\n");
        hash_of(&[("main.sv", &src)], salvo_core::typekey::keyed("Relay", "main"))
    };
    let hash = relay("qty: Int");
    assert_eq!(
        hash,
        salvo_core::protocol_hash("one((Inventory.Clear§main{}|Inventory.Restock§main{Int}));pass(((Inventory.Clear§main{}|Inventory.Restock§main{Int})|Payments.Charge§main{Long}));"),
        "the members' message structs, by key"
    );
    assert_eq!(hash, "96bc6bbf44b1ca82", "the pinned hash");
    assert_ne!(hash, relay("qty: Long"), "a carried message's payload is part of the protocol");
}

/// [actor-protocol-hash] [union-wire] A tag over a type parameter hashes the instance's payload:
/// `Outcome<Int>` and `Outcome<Str>` are different protocols.
#[test]
fn a_tag_over_a_type_parameter_hashes_its_instance() {
    let ledger = |param: &str| {
        let src = format!("type Outcome<T> = Done T | Fail Str\nactor effect Ledger {{ send fn put(o: {param}) => !o }}\n");
        hash_of(&[("main.sv", &src)], salvo_core::typekey::keyed("Ledger", "main"))
    };
    let int = ledger("Outcome<Int>");
    assert_eq!(int, salvo_core::protocol_hash("put((Done:Int|Fail:Str));"));
    assert_ne!(int, ledger("Outcome<Str>"), "the payload is the instance's");
}

/// [actor-protocol-hash] [union-wire] An optional of a named union is its arms and `None`, one set.
#[test]
fn an_optional_of_a_named_union_hashes_the_flat_set() {
    let src = "type Shape = Circle Int | Square Int\nactor effect Ledger { send fn put(s: Shape?) => !s }\n";
    let hash = hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Ledger", "main"));
    assert_eq!(hash, salvo_core::protocol_hash("put((Circle:Int|None|Square:Int));"));
}

/// [actor-protocol-hash] [union-wire] A one-arm subset written with its dotted arm is that arm.
#[test]
fn a_dotted_arm_hashes_as_its_tag() {
    let src = "actor effect Ledger { send fn put(r: Result<Int, Str>.Ok) => !r }\n";
    let hash = hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Ledger", "main"));
    assert_eq!(hash, salvo_core::protocol_hash("put(Ok:Int);"));
}

/// [actor-protocol-hash] Every written type of a protocol is read as the checker lowered it:
/// claims over parameters, groups, optionals, named, one-arm and literal unions, held sets and
/// structural unions in fields (the probe kept beside the build's notes, pinned).
#[test]
fn every_written_shape_of_a_protocol_hashes_as_the_checker_types_it() {
    let src = "provenance qualifier Good<T> for T\n\
        struct Box<T> {\n    v: Good T\n    w: List<T>\n}\n\
        struct Group<T> {\n    a: Good (T)\n    b: Good List<T>\n    c: T?\n}\n\
        struct Pair<T> {\n    a: T\n}\n\
        type IS = Int | Str\n\
        type Shape = Circle Int | Square Int\n\
        type Count = Num Int\n\
        type Mode = \"fast\" | \"slow\"\n\
        struct Holder {\n    items: List<Int | Str>\n    shape: Shape\n    n: Count\n    m: Mode\n    maybe: Shape?\n}\n\
        actor effect Inventory {\n    send fn put(b: Box<Int>, g: Group<Str>, p: Pair<Good Str>, u: Int | Str, h: Holder) => !b, !g, !p, !u, !h\n}\n";
    let hash = hash_of(&[("main.sv", src)], salvo_core::typekey::keyed("Inventory", "main"));
    assert_eq!(
        hash,
        salvo_core::protocol_hash(
            "put({Int,List<Int>},{Str,List<Str>,(None|Str)},{Str},(Int|Str),{List<(Int|Str)>,(Circle:Int|Square:Int),Num:Int,(\"fast\"|\"slow\"),(Circle:Int|None|Square:Int)});"
        )
    );
    assert_eq!(hash, "150b06571c10ac08", "the pinned hash");
}

/// [net-wire-format] [decl-env] A generic struct's wire form is judged with its parameters free:
/// a field over a parameter blocks nothing, so `Box<T>` gets a codec, and so does a generic
/// actor effect over it.
#[test]
fn a_generic_struct_has_a_wire_form_with_its_parameters_free() {
    let src = "struct Box<T> {\n    items: List<T>\n    one: T\n}\nactor effect Store<T> {\n    send fn put(b: Box<T>) => !b\n}\n";
    let checked = salvo_testkit::front::check(&[("main.sv", src)]);
    assert!(checked.errors().is_empty(), "{:?}", checked.errors());
    let symbols = salvo_core::Symbols::collect(&checked.program);
    symbols.seed_ref_keys(&checked.checked.type_ref_span_keys);
    let env = salvo_core::DeclEnv::new(&symbols, &checked.checked.written_types);
    let key = salvo_core::typekey::keyed("Box", "main");
    assert!(salvo_core::struct_has_wire_form(&env, symbols.structs[key]));
    let store = salvo_core::typekey::keyed("Store", "main");
    assert!(salvo_core::effect_has_wire_form(&env, symbols.effects[store]));
    assert!(checked.checked.wire_effects.contains(store));
}

/// [decl-env] Every declared type a walker reads has the checker's row: each struct field, alias
/// target (a declared union's body included) and actor message parameter of std and of a program
/// that checks clean.
#[test]
fn every_declared_type_node_has_a_row() {
    let src = "type IS = Int | Str\ntype Shape = Circle Int | Square Int\nstruct Holder<T> {\n    items: List<T>\n    pairs: List<Int | Str>\n    shape: Shape?\n}\nactor effect Ledger {\n    send fn put(h: Holder<Int>, s: Shape) => !h, !s\n}\n";
    let checked = salvo_testkit::front::check(&[("main.sv", src)]);
    assert!(checked.errors().is_empty(), "{:?}", checked.errors());
    let rows = &checked.checked.written_types;
    let mut missing = Vec::new();
    for (file, module) in checked.program.files.iter().zip(&checked.program.modules) {
        let mut want = |t: &salvo_syntax::ast::Type| {
            if !rows.contains_key(&salvo_core::check::written_type_key(t)) {
                missing.push(format!("{}:{:?} {}", file.name, t.span(), salvo_syntax::print::type_text(t)));
            }
        };
        for item in &module.items {
            match item {
                salvo_syntax::ast::Item::Struct(s) => s.fields.iter().filter_map(|f| f.ty.as_ref()).for_each(&mut want),
                salvo_syntax::ast::Item::Type(a) if !a.comptime => a.alias.iter().for_each(&mut want),
                salvo_syntax::ast::Item::Effect(e) if e.is_actor => {
                    e.fns.iter().filter(|f| f.is_send).flat_map(|f| &f.params).filter(|p| !p.implicit).for_each(|p| want(&p.ty))
                }
                _ => {}
            }
        }
    }
    assert!(missing.is_empty(), "declared types with no row: {missing:#?}");
}
