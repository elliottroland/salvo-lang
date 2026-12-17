// [lit-subset] [union-ceiling] A declaration's literals beside other arms are arms of its ceiling,
// each tagged by its value; a declaration whose own arms were refused gives its uses no type
// [type-unknown-lenient], and one with only a warning keeps its type.

//--- a_literal_beside_other_arms_is_an_arm
type Mixed = "x" | "y" | Fst Int

fn take(s: "x" | "y") [] -> Int { return 1 }
fn text(s: Str) [] -> Int { return 2 }

fn use_it(m: Mixed) [] -> Int {
    //~ type[Mixed]
    type?(m)
    // [union-literal-binder] Narrowed to its literal, the arm is the arm: its payload, the base
    // type, is reached by a binder.
    if m is "x" s {
        //~ type[Str in m]
        type?(s)
        return text(s)
    }
    return 0
}

// A part of only literals is a literal union, a subset of its base, whatever its size.
fn a_literal_part_fits_its_literals_and_its_base(m: Mixed) [] -> Int {
    if m is "x" {
        return take(m)
    }
    if m is "y" {
        return text(m)
    }
    return 0
}

fn several_literals_bind_the_base(m: Mixed) [] -> Int {
    if m is "x" | "y" s {
        //~ type[Str]
        type?(s)
        return text(s)
    }
    return 0
}

fn a_when_arm_binds_the_base(m: Mixed) [] -> Int {
    return when m {
        is "x" | "y" t { text(t) }
        is Fst n { n }
    }
}

fn build() [] -> Mixed {
    return "y"
}

fn arms(m: Mixed) [] -> Int {
    return when m {
        is "x" { 1 }
        is "y" { 2 }
        is Fst m_fst { m_fst }
    }
}

//--- a_refused_declaration_gives_its_uses_no_type
struct Nul {}

//~ error[union-decl:untagged-variable]
type Opt<T> = T | Nul

// The use is no `Int | Nul`: reading it as an `Int` reports nothing more.
fn read(o: Opt<Int>) [] -> Int => o {
    let n: Int = o
    return n
}

//--- a_declaration_with_only_a_warning_keeps_its_type
// A claim below an arm's top keeps the structural expansion; a tag close to a type's name is only a
// warning, so the use keeps that type and a wrong use is still reported.
//~ warning[union-decl:tag-like-type]
type L = Lsit List<NonEmpty Str> | Str

fn read(l: L) [] -> Int => l {
    //~ error[var-let-infer:annotation-mismatch]
    let n: Int = l
    return n
}
