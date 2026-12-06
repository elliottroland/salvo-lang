// [union-arm-home] An operator on a union is declared only in a file that
// defines every arm: an arm's base type's file, or, for an arm built from
// type variables (`Ok T`, `Ok List<T>`), its qualifier's. `None` neither
// gives nor denies a home; a bare type variable arm has none, nor does an arm
// whose qualifiers are declared in several files. A named union is not its
// own home. `std.core.union` is the one exempt file (`eq<T>(T?, T?)`).

//--- allowed_where_every_arm_is_defined
// `json.sv` defines `Json`'s arms, the namespaced structs and the qualifiers
// `Good` and `Bad`, so each of these is its file's to declare.
// FILE: json.sv
export namespace Json {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T

// All arms the file's own, through a named union and written out.
export fn to_str(j: Json) [] -> Str => j { return "json" }
export fn cmp(a: Num | Txt, b: Num | Txt) [] -> Int => a, b { return 0 }
// An optional of the file's own type: `None` is neutral.
export fn eq(a: Json?, b: Json?) [] -> Bool => a, b { return true }
// A concrete base is its own file's, whatever its qualifiers (std's `Ok`
// and `Err` here).
export fn eq(a: Ok Json.Number | Err Json.ParseError, b: Ok Json.Number | Err Json.ParseError) [] -> Bool => a, b { return true }
// Arms built from type variables are their qualifiers'.
export fn eq<T, S>(a: Good T | Bad S, b: Good T | Bad S) [] -> Bool => a, b { return true }
export fn to_str<T>(a: Good List<T> | Bad T) [] -> Str => a { return "g" }
// Qualifiers over a group of type parameters, alone or as an arm.
export fn cmp<T, S>(a: Good (T | S), b: Good (T | S)) [] -> Int => a, b { return 0 }
export fn cmp<T, S>(a: Good (T | S) | Nul, b: Good (T | S) | Nul) [] -> Int => a, b { return 0 }
// A generic alias's parameters are the arguments written at the use, through
// aliases of aliases: `Wrapped<V>` is `Good V | Nul`, `Twice<Num>` is
// `Num | Nul | Txt`.
export type Wrapped<T> = Good T | Nul
export fn to_str<V>(w: Wrapped<V>) [] -> Str => w { return "w" }
export type Either<T> = T | Nul
export type Twice<U> = Either<U> | Txt
export fn eq(a: Twice<Num>, b: Twice<Num>) [] -> Bool => a, b { return true }
// An alias of an alias keeps its argument: `Alias<V>` is `Good V | Nul`.
export type Alias<T> = Wrapped<T>
export fn eq<V>(a: Alias<V>, b: Alias<V>) [] -> Bool => a, b { return true }
// The remedy for a custom identity: a stamp of another name.
export type Pair = Json | Str
export fn pair_eq(a: Pair, b: Pair) [] -> Bool => a, b by eq@auto

//--- refused_where_an_arm_is_another_files
// FILE: json.sv
export namespace Json {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T

export fn eq(a: Json, b: Json) [] -> Bool => a, b { return true }
export fn hash(j: Json) [] -> Long => j { return 0L }
// `Str` is `std.core.string`'s.
//~ error[union-arm-home:foreign-arm]
export fn eq(a: Json | Str, b: Json | Str) [] -> Bool => a, b { return true }
// A stamp is a declaration too: a clause's is refused at its `by` site
// (`Hashed` stamps `eq` and `hash`; `hash` is no operator), and a written
// one like any fn.
//~ error[union-arm-home:by-clause]
export type Key = Json | Str : Eq<self> by auto
//~ error[union-arm-home:by-clause]
export type HashedKey = Json | Str : Hashed<self> by auto
export type Plain = Json | Str
//~ error[union-arm-home:foreign-arm]
export fn eq(a: Plain, b: Plain) [] -> Bool => a, b by auto
// Through aliases: an alias of one type is that type (`Id<Str>` is `Str`),
// a qualified alias is its qualifier's (`Okish<V>` is `Ok V`, `std.core.result`'s),
// and an argument of a concrete type is that type's (`Twice<Str>` holds
// `Good Str`, `std.core.string`'s).
export type Okish<T> = Ok T
//~ error[union-arm-home:foreign-arm]
export fn to_str<V>(a: Okish<V> | Nul) [] -> Str => a { return "o" }
export type Wrapped<T> = Good T | Nul
export type Twice<U> = Wrapped<U> | Txt
//~ error[union-arm-home:foreign-arm]
export fn cmp(a: Twice<Str>, b: Twice<Str>) [] -> Int => a, b { return 0 }
// The same through an alias of an alias (`Alias<Str>` is `Good Str | Nul`),
// and an alias of an alias of one type (`G<Str>` is `Str`).
export type Alias<T> = Wrapped<T>
//~ error[union-arm-home:foreign-arm]
export fn eq(a: Alias<Str>, b: Alias<Str>) [] -> Bool => a, b { return true }
export type Id<T> = T
export type G<T> = Id<T>
//~ error[op-unique-shape:outside-home]
export fn to_str(g: G<Str>) [] -> Str => g { return "g" }
// A clause on a generic named union is refused at its `by` site too.
//~ error[union-arm-home:by-clause]
export type Opt<T> = T | Nul : Eq<self> by auto
// `Ok T` is `std.core.result`'s.
//~ error[union-arm-home:foreign-arm]
export fn to_str<T>(a: Good T | Ok T) [] -> Str => a { return "m" }
// A bare type variable arm has no home.
//~ error[union-arm-home:no-home]
export fn cmp<T>(a: T | Nul, b: T | Nul) [] -> Int => a, b { return 0 }
// Nor has an arm whose qualifiers are declared in two files (`Good` here,
// `Ok` in `std.core.result`), or only the language's own (`Mut`).
//~ error[union-arm-home:no-home]
export fn cmp<T>(a: Good Ok T | Nul, b: Good Ok T | Nul) [] -> Int => a, b { return 0 }
//~ error[union-arm-home:no-home]
export fn to_str<T>(a: Mut T | Nul) [] -> Str => a { return "m" }

// FILE: main.sv
import json

// `None` alone is `std.core.union`'s.
//~ error[union-arm-home:only-none]
fn eq(a: None, b: None) [] -> Bool => a, b { return true }
// The arms of std's types are std's, whether written out or named.
//~ error[union-arm-home:foreign-arm]
fn to_str(x: Str | Int) [] -> Str => x { return "u" }
type StrOrInt = Str | Int
//~ error[union-arm-home:foreign-arm]
fn eq(a: StrOrInt, b: StrOrInt) [] -> Bool => a, b { return true }
// `Ok T | Err S` is `std.core.result`'s, not this file's.
//~ error[union-arm-home:foreign-arm]
fn eq<T, S>(a: Ok T | Err S, b: Ok T | Err S) [] -> Bool => a, b { return true }
// `Json`'s arms, its namespace's structs and its qualifiers are `json.sv`'s.
//~ error[union-arm-home:foreign-arm]
fn to_str(a: Json?) [] -> Str => a { return "r" }
//~ error[union-arm-home:foreign-arm]
fn cmp(a: Num | Txt, b: Num | Txt) [] -> Int => a, b { return 0 }
//~ error[union-arm-home:foreign-arm]
fn eq(a: Ok Json.Number | Err Json.ParseError, b: Ok Json.Number | Err Json.ParseError) [] -> Bool => a, b { return true }
//~ error[union-arm-home:foreign-arm]
fn to_str<T, S>(a: Good T | Bad S) [] -> Str => a { return "g" }
//~ error[union-arm-home:foreign-arm]
fn to_str<T>(a: Good List<T> | Nul) [] -> Str => a { return "l" }
// A generic alias at a concrete argument is the argument's
// (`Result<Int>` is `Ok Int | Err Int`), and an alias of one type is it.
type Result<T> = Ok T | Err T
//~ error[union-arm-home:foreign-arm]
fn eq(a: Result<Int>, b: Result<Int>) [] -> Bool => a, b { return true }
type Id<T> = T
type IdPair = IdStr Id<Str> | IdInt Id<Int>
//~ error[union-arm-home:foreign-arm]
fn eq(a: IdStr Id<Str> | IdInt Id<Int>, b: IdStr Id<Str> | IdInt Id<Int>) [] -> Bool => a, b { return true }

//--- an_imported_named_union_carries_no_operator_by_auto
// The back door the rule closes: a named union is structural, so its `eq`
// would be the `eq` of `Str | Int` in every file importing the name. The
// clause is refused, and so `==` on the anonymous union finds nothing.
// FILE: lib.sv
//~ error[union-arm-home:by-clause]
export type StrOrInt = Str | Int : Eq<self> by auto

// FILE: main.sv
import lib.StrOrInt

fn same(a: Str | Int, b: Str | Int) [] -> Bool => a, b {
    //~ error[call-resolve:no-overload]
    return a == b
}

//--- an_imported_named_union_carries_no_operator_from_its_body
// The same through a function in the union's body: it would make `1 == "x"`
// true in an importing file.
// FILE: lib.sv
export type StrOrInt = Str | Int {
    //~ error[union-arm-home:foreign-arm]
    fn eq(a: StrOrInt, b: StrOrInt) [] -> Bool => a, b { return true }
}

// FILE: main.sv
import lib.StrOrInt

fn main() [use] {
    use StdConsole()
    //~ error[call-resolve:no-overload]
    println("${1 == "x"}")
}

//--- an_unresolved_qualifier_is_reported_once
// A misspelled qualifier is the resolver's error alone: the arm is not
// judged.
struct Nul {}
//~ error[name-resolve:unknown-type]
fn to_str<T>(a: Gdo T | Nul) [] -> Str => a { return "t" }
