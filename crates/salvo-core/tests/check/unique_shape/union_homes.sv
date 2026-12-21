// [union-arm-home] An operator on a union is declared only in a file that
// defines every arm: an arm's base type's file, or, for an arm built from
// type variables (`Valid T`, `Valid List<T>`), its qualifier's. `None` neither
// gives nor denies a home; a bare type variable arm has none, nor does an arm
// whose qualifiers are declared in several files. [union-nominal] A named
// union of plain arms is a type of its own and its file is its home, whatever
// its arms are; one with a `None`, a claim or a type-variable arm is still
// read per arm. `std.core.union` is the one exempt file (`eq<T>(T?, T?)`).

//--- allowed_where_every_arm_is_defined
// `json.sv` defines `Json`'s arms, the namespaced structs and the qualifiers
// `Good` and `Bad`, so each of these is its file's to declare.
// FILE: json.sv
export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
// A set of claimed arms is held by a declaration of those arms, whatever its
// claims (`Good` and `Bad` here), and is that union's.
export type Parsed = Good Parse.Number | Bad Parse.ParseError
// Qualifiers over a group of type parameters (a tagged union of them), alone or as an arm.
export type Both<T, S> = Left T | Right S
export type GoodBoth<T, S> = Good Both<T, S> | Nul
// A generic alias's parameters are the arguments written at the use, through
// aliases of aliases: `Wrapped<V>` is `Wrap (Good V) | Nul` (a claimed type
// variable names no tag), `Twice<Num>` is `Num | Nul | Txt`.
export type Wrapped<T> = Wrap (Good T) | Nul
export type Either<T> = Some T | Nul
export type Twice<U> = Either<U> | Txt
// An alias of an alias keeps its argument: `Alias<V>` is `Wrapped<V>`.
export type Alias<T> = Wrapped<T>
// A named union is its own home, a named union among its arms too: `Pair`
// is declared here, so its `eq` is this file's.
export type Pair = Json | Str


// All arms the file's own, through a named union and written out.
export fn to_str(j: Json) [] -> Str => j { return "json" }
export fn cmp(a: Num | Txt, b: Num | Txt) [] -> Int => a, b { return 0 }
// An optional of the file's own type: `None` is neutral.
export fn eq(a: Json?, b: Json?) [] -> Bool => a, b { return true }

//--- allowed_where_every_arm_is_defined (2)
// `json.sv` defines `Json`'s arms, the namespaced structs and the qualifiers
// `Good` and `Bad`, so each of these is its file's to declare.
// FILE: json.sv
export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
// A set of claimed arms is held by a declaration of those arms, whatever its
// claims (`Good` and `Bad` here), and is that union's.
export type Parsed = Good Parse.Number | Bad Parse.ParseError
// Qualifiers over a group of type parameters (a tagged union of them), alone or as an arm.
export type Both<T, S> = Left T | Right S
export type GoodBoth<T, S> = Good Both<T, S> | Nul
// A generic alias's parameters are the arguments written at the use, through
// aliases of aliases: `Wrapped<V>` is `Wrap (Good V) | Nul` (a claimed type
// variable names no tag), `Twice<Num>` is `Num | Nul | Txt`.
export type Wrapped<T> = Wrap (Good T) | Nul
export type Either<T> = Some T | Nul
export type Twice<U> = Either<U> | Txt
// An alias of an alias keeps its argument: `Alias<V>` is `Wrapped<V>`.
export type Alias<T> = Wrapped<T>
// A named union is its own home, a named union among its arms too: `Pair`
// is declared here, so its `eq` is this file's.
export type Pair = Json | Str

export fn to_str<V>(w: Wrapped<V>) [] -> Str => w { return "w" }
export fn cmp<T, S>(a: Good Both<T, S>, b: Good Both<T, S>) [] -> Int => a, b { return 0 }
// (A set of claimed type-variable arms, `Good T | Bad S`, has no holder: a declaration tags such
// arms, and a tagged arm holds no untagged written one. `refused_where_an_arm_is_another_files`
// shows it refused.)
export fn eq(a: Good Parse.Number | Bad Parse.ParseError, b: Good Parse.Number | Bad Parse.ParseError) [] -> Bool => a, b { return true }
export fn Json.eq(a: Json?, b: Json?) [] -> Bool => a, b { return true }

//--- allowed_where_every_arm_is_defined (3)
// `json.sv` defines `Json`'s arms, the namespaced structs and the qualifiers
// `Good` and `Bad`, so each of these is its file's to declare.
// FILE: json.sv
export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
// A set of claimed arms is held by a declaration of those arms, whatever its
// claims (`Good` and `Bad` here), and is that union's.
export type Parsed = Good Parse.Number | Bad Parse.ParseError
// Qualifiers over a group of type parameters (a tagged union of them), alone or as an arm.
export type Both<T, S> = Left T | Right S
export type GoodBoth<T, S> = Good Both<T, S> | Nul
// A generic alias's parameters are the arguments written at the use, through
// aliases of aliases: `Wrapped<V>` is `Wrap (Good V) | Nul` (a claimed type
// variable names no tag), `Twice<Num>` is `Num | Nul | Txt`.
export type Wrapped<T> = Wrap (Good T) | Nul
export type Either<T> = Some T | Nul
export type Twice<U> = Either<U> | Txt
// An alias of an alias keeps its argument: `Alias<V>` is `Wrapped<V>`.
export type Alias<T> = Wrapped<T>
// A named union is its own home, a named union among its arms too: `Pair`
// is declared here, so its `eq` is this file's.
export type Pair = Json | Str

export fn cmp<T, S>(a: Good Both<T, S> | Nul, b: Good Both<T, S> | Nul) [] -> Int => a, b { return 0 }
export fn eq(a: Twice<Num>, b: Twice<Num>) [] -> Bool => a, b { return true }
export fn Json.eq(a: Json?, b: Json?) [] -> Bool => a, b { return true }

//--- allowed_where_every_arm_is_defined (4)
// `json.sv` defines `Json`'s arms, the namespaced structs and the qualifiers
// `Good` and `Bad`, so each of these is its file's to declare.
// FILE: json.sv
export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
// A set of claimed arms is held by a declaration of those arms, whatever its
// claims (`Good` and `Bad` here), and is that union's.
export type Parsed = Good Parse.Number | Bad Parse.ParseError
// Qualifiers over a group of type parameters (a tagged union of them), alone or as an arm.
export type Both<T, S> = Left T | Right S
export type GoodBoth<T, S> = Good Both<T, S> | Nul
// A generic alias's parameters are the arguments written at the use, through
// aliases of aliases: `Wrapped<V>` is `Wrap (Good V) | Nul` (a claimed type
// variable names no tag), `Twice<Num>` is `Num | Nul | Txt`.
export type Wrapped<T> = Wrap (Good T) | Nul
export type Either<T> = Some T | Nul
export type Twice<U> = Either<U> | Txt
// An alias of an alias keeps its argument: `Alias<V>` is `Wrapped<V>`.
export type Alias<T> = Wrapped<T>
// A named union is its own home, a named union among its arms too: `Pair`
// is declared here, so its `eq` is this file's.
export type Pair = Json | Str

export fn eq<V>(a: Alias<V>, b: Alias<V>) [] -> Bool => a, b { return true }
export fn Json.eq(a: Json?, b: Json?) [] -> Bool => a, b { return true }

//--- allowed_where_every_arm_is_defined (5)
// `json.sv` defines `Json`'s arms, the namespaced structs and the qualifiers
// `Good` and `Bad`, so each of these is its file's to declare.
// FILE: json.sv
export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
// A set of claimed arms is held by a declaration of those arms, whatever its
// claims (`Good` and `Bad` here), and is that union's.
export type Parsed = Good Parse.Number | Bad Parse.ParseError
// Qualifiers over a group of type parameters (a tagged union of them), alone or as an arm.
export type Both<T, S> = Left T | Right S
export type GoodBoth<T, S> = Good Both<T, S> | Nul
// A generic alias's parameters are the arguments written at the use, through
// aliases of aliases: `Wrapped<V>` is `Wrap (Good V) | Nul` (a claimed type
// variable names no tag), `Twice<Num>` is `Num | Nul | Txt`.
export type Wrapped<T> = Wrap (Good T) | Nul
export type Either<T> = Some T | Nul
export type Twice<U> = Either<U> | Txt
// An alias of an alias keeps its argument: `Alias<V>` is `Wrapped<V>`.
export type Alias<T> = Wrapped<T>
// A named union is its own home, a named union among its arms too: `Pair`
// is declared here, so its `eq` is this file's.
export type Pair = Json | Str

export fn eq(a: Pair, b: Pair) [] -> Bool => a, b by auto/eq
export fn Json.eq(a: Json?, b: Json?) [] -> Bool => a, b { return true }

//--- refused_where_an_arm_is_another_files
// FILE: claims.sv
export provenance qualifier Valid<T> for T

// FILE: json.sv
import claims/

export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
export type Parsed = Good Parse.Number | Bad Parse.ParseError
export fn hash(j: Json) [] -> Long => j { return 0L }
// Each named union of the same arms is a type of its own, at home here: a
// clause on one, or a written fn on another, is this file's.
export type Key = Json | Str : Eq<self> by auto/
export type HashedKey = Json | Str : Hashed<self> by auto/
export type Plain = Json | Str
// Through aliases: an alias of one type is that type (`Id<Str>` is `Str`),
// a qualified alias is its qualifier's (`Okish<V>` is `Valid V`, `claims`'),
// and an argument of a concrete type is that type's (`Twice<Str>` holds
// `Good Str`, `std.core.string`'s).
export type Okish<T> = Valid T
export type Wrapped<T> = Wrap (Good T) | Nul
export type Twice<U> = Wrapped<U> | Txt
// The same through an alias of an alias (`Alias<Str>` is `Good Str | Nul`),
// and an alias of an alias of one type (`G<Str>` is `Str`).
export type Alias<T> = Wrapped<T>
export type Id<T> = T
export type G<T> = Id<T>
// A clause on a generic named union is refused at its `by` site too.
//~ error[union-decl:untagged-variable]
//~ error[union-arm-home:by-clause]
export type Opt<T> = T | Nul : Eq<self> by auto/


export fn eq(a: Json, b: Json) [] -> Bool => a, b { return true }
// A set written with an arm qualified by its union is that union's: this
// file's.
export fn to_str(a: Plain.(Json | Str)) [] -> Str => a { return "p" }
//~ error[union-arm-home:foreign-arm]
export fn cmp(a: Twice<Str>, b: Twice<Str>) [] -> Int => a, b { return 0 }
// FILE: main.sv
import json/
type StrOrInt = Str | Int
// A generic alias at a concrete argument is the argument's
// (`Same<Int>` is `Result<Int, Int>`), and an alias of one type is it.
type Same<T> = Result<T, T>
type Id<T> = T
type IdPair = IdStr Id<Str> | IdInt Id<Int>


// `None` alone is `std.core.union`'s.
//~ error[union-arm-home:only-none]
fn eq(a: None, b: None) [] -> Bool => a, b { return true }
// The arms of std's types are std's where a set is written out and no arm
// names its union, though a union of this file holds it; a union this file
// names, or qualifies an arm with, is its own.
//~ error[union-arm-home:foreign-arm]
fn to_str(x: Str | Int) [] -> Str => x { return "u" }
fn cmp(a: StrOrInt.(Str | Int), b: StrOrInt.(Str | Int)) [] -> Int => a, b { return 0 }

//--- refused_where_an_arm_is_another_files (2)
// FILE: claims.sv
export provenance qualifier Valid<T> for T

// FILE: json.sv
import claims/

export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
export type Parsed = Good Parse.Number | Bad Parse.ParseError
export fn hash(j: Json) [] -> Long => j { return 0L }
// Each named union of the same arms is a type of its own, at home here: a
// clause on one, or a written fn on another, is this file's.
export type Key = Json | Str : Eq<self> by auto/
export type HashedKey = Json | Str : Hashed<self> by auto/
export type Plain = Json | Str
// Through aliases: an alias of one type is that type (`Id<Str>` is `Str`),
// a qualified alias is its qualifier's (`Okish<V>` is `Valid V`, `claims`'),
// and an argument of a concrete type is that type's (`Twice<Str>` holds
// `Good Str`, `std.core.string`'s).
export type Okish<T> = Valid T
export type Wrapped<T> = Wrap (Good T) | Nul
export type Twice<U> = Wrapped<U> | Txt
// The same through an alias of an alias (`Alias<Str>` is `Good Str | Nul`),
// and an alias of an alias of one type (`G<Str>` is `Str`).
export type Alias<T> = Wrapped<T>
export type Id<T> = T
export type G<T> = Id<T>
// A clause on a generic named union is refused at its `by` site too.
//~ error[union-decl:untagged-variable]
//~ error[union-arm-home:by-clause]
export type Opt<T> = T | Nul : Eq<self> by auto/

export fn eq(a: Plain, b: Plain) [] -> Bool => a, b by auto/
export fn Json.eq(a: Json, b: Json) [] -> Bool => a, b { return true }
//~ error[union-arm-home:foreign-arm]
//~ error[union-set:none]
export fn to_str<V>(a: Okish<V> | Nul) [] -> Str => a { return "o" }
// A bare type variable arm has no home.
//~ error[union-set:untagged-variable]
//~ error[union-set:untagged-variable]
//~ error[union-arm-home:no-home]
export fn cmp<T>(a: T | Nul, b: T | Nul) [] -> Int => a, b { return 0 }
// FILE: main.sv
import json/
type StrOrInt = Str | Int
// A generic alias at a concrete argument is the argument's
// (`Same<Int>` is `Result<Int, Int>`), and an alias of one type is it.
type Same<T> = Result<T, T>
type Id<T> = T
type IdPair = IdStr Id<Str> | IdInt Id<Int>

fn eq(a: StrOrInt, b: StrOrInt) [] -> Bool => a, b { return true }
// `Json`'s arms, its namespace's structs and its qualifiers are `json.sv`'s.
//~ error[union-arm-home:foreign-arm]
fn to_str(a: Json?) [] -> Str => a { return "r" }
//~ error[union-arm-home:foreign-arm]
fn cmp(a: Num | Txt, b: Num | Txt) [] -> Int => a, b { return 0 }

//--- refused_where_an_arm_is_another_files (3)
// FILE: claims.sv
export provenance qualifier Valid<T> for T

// FILE: json.sv
import claims/

export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
export type Parsed = Good Parse.Number | Bad Parse.ParseError
export fn hash(j: Json) [] -> Long => j { return 0L }
// Each named union of the same arms is a type of its own, at home here: a
// clause on one, or a written fn on another, is this file's.
export type Key = Json | Str : Eq<self> by auto/
export type HashedKey = Json | Str : Hashed<self> by auto/
export type Plain = Json | Str
// Through aliases: an alias of one type is that type (`Id<Str>` is `Str`),
// a qualified alias is its qualifier's (`Okish<V>` is `Valid V`, `claims`'),
// and an argument of a concrete type is that type's (`Twice<Str>` holds
// `Good Str`, `std.core.string`'s).
export type Okish<T> = Valid T
export type Wrapped<T> = Wrap (Good T) | Nul
export type Twice<U> = Wrapped<U> | Txt
// The same through an alias of an alias (`Alias<Str>` is `Good Str | Nul`),
// and an alias of an alias of one type (`G<Str>` is `Str`).
export type Alias<T> = Wrapped<T>
export type Id<T> = T
export type G<T> = Id<T>
// A clause on a generic named union is refused at its `by` site too.
//~ error[union-decl:untagged-variable]
//~ error[union-arm-home:by-clause]
export type Opt<T> = T | Nul : Eq<self> by auto/

//~ error[union-arm-home:foreign-arm]
export fn eq(a: Alias<Str>, b: Alias<Str>) [] -> Bool => a, b { return true }
export fn Json.eq(a: Json, b: Json) [] -> Bool => a, b { return true }
//~ error[op-unique-shape:outside-home]
export fn to_str(g: G<Str>) [] -> Str => g { return "g" }
// Nor has an arm whose qualifiers are declared in two files (`Good` here,
// `Valid` in `claims`), or only the language's own (`Mut`).
//~ error[union-arm-home:no-home]
//~ error[union-set:none]
//~ error[union-set:none]
export fn cmp<T>(a: Good Valid T | Nul, b: Good Valid T | Nul) [] -> Int => a, b { return 0 }
// FILE: main.sv
import json/
type StrOrInt = Str | Int
// A generic alias at a concrete argument is the argument's
// (`Same<Int>` is `Result<Int, Int>`), and an alias of one type is it.
type Same<T> = Result<T, T>
type Id<T> = T
type IdPair = IdStr Id<Str> | IdInt Id<Int>

// `Result<T, S>` is `std.core.result`'s, not this file's.
//~ error[union-arm-home:foreign-arm]
fn eq<T, S>(a: Result<T, S>, b: Result<T, S>) [] -> Bool => a, b { return true }
//~ error[union-arm-home:foreign-arm]
//~ error[union-set:none]
fn to_str<T, S>(a: Good T | Bad S) [] -> Str => a { return "g" }

//--- refused_where_an_arm_is_another_files (4)
// FILE: claims.sv
export provenance qualifier Valid<T> for T

// FILE: json.sv
import claims/

export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
export type Parsed = Good Parse.Number | Bad Parse.ParseError
export fn hash(j: Json) [] -> Long => j { return 0L }
// Each named union of the same arms is a type of its own, at home here: a
// clause on one, or a written fn on another, is this file's.
export type Key = Json | Str : Eq<self> by auto/
export type HashedKey = Json | Str : Hashed<self> by auto/
export type Plain = Json | Str
// Through aliases: an alias of one type is that type (`Id<Str>` is `Str`),
// a qualified alias is its qualifier's (`Okish<V>` is `Valid V`, `claims`'),
// and an argument of a concrete type is that type's (`Twice<Str>` holds
// `Good Str`, `std.core.string`'s).
export type Okish<T> = Valid T
export type Wrapped<T> = Wrap (Good T) | Nul
export type Twice<U> = Wrapped<U> | Txt
// The same through an alias of an alias (`Alias<Str>` is `Good Str | Nul`),
// and an alias of an alias of one type (`G<Str>` is `Str`).
export type Alias<T> = Wrapped<T>
export type Id<T> = T
export type G<T> = Id<T>
// A clause on a generic named union is refused at its `by` site too.
//~ error[union-decl:untagged-variable]
//~ error[union-arm-home:by-clause]
export type Opt<T> = T | Nul : Eq<self> by auto/

export fn Json.eq(a: Json, b: Json) [] -> Bool => a, b { return true }
// `Valid T` is `claims`'.
//~ error[union-arm-home:foreign-arm]
//~ error[union-set:none]
export fn to_str<T>(a: Good T | Valid T) [] -> Str => a { return "m" }
// FILE: main.sv
import json/
type StrOrInt = Str | Int
// A generic alias at a concrete argument is the argument's
// (`Same<Int>` is `Result<Int, Int>`), and an alias of one type is it.
type Same<T> = Result<T, T>
type Id<T> = T
type IdPair = IdStr Id<Str> | IdInt Id<Int>

//~ error[union-arm-home:foreign-arm]
fn eq(a: Good Parse.Number | Bad Parse.ParseError, b: Good Parse.Number | Bad Parse.ParseError) [] -> Bool => a, b { return true }
//~ error[union-arm-home:foreign-arm]
//~ error[union-set:none]
fn to_str<T>(a: Good List<T> | Nul) [] -> Str => a { return "l" }

//--- refused_where_an_arm_is_another_files (5)
// FILE: claims.sv
export provenance qualifier Valid<T> for T

// FILE: json.sv
import claims/

export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
export type Parsed = Good Parse.Number | Bad Parse.ParseError
export fn hash(j: Json) [] -> Long => j { return 0L }
// Each named union of the same arms is a type of its own, at home here: a
// clause on one, or a written fn on another, is this file's.
export type Key = Json | Str : Eq<self> by auto/
export type HashedKey = Json | Str : Hashed<self> by auto/
export type Plain = Json | Str
// Through aliases: an alias of one type is that type (`Id<Str>` is `Str`),
// a qualified alias is its qualifier's (`Okish<V>` is `Valid V`, `claims`'),
// and an argument of a concrete type is that type's (`Twice<Str>` holds
// `Good Str`, `std.core.string`'s).
export type Okish<T> = Valid T
export type Wrapped<T> = Wrap (Good T) | Nul
export type Twice<U> = Wrapped<U> | Txt
// The same through an alias of an alias (`Alias<Str>` is `Good Str | Nul`),
// and an alias of an alias of one type (`G<Str>` is `Str`).
export type Alias<T> = Wrapped<T>
export type Id<T> = T
export type G<T> = Id<T>
// A clause on a generic named union is refused at its `by` site too.
//~ error[union-decl:untagged-variable]
//~ error[union-arm-home:by-clause]
export type Opt<T> = T | Nul : Eq<self> by auto/

export fn Json.eq(a: Json, b: Json) [] -> Bool => a, b { return true }
//~ error[union-arm-home:no-home]
export fn to_str<T>(a: Mut T | Nul) [] -> Str => a { return "m" }
// FILE: main.sv
import json/
type StrOrInt = Str | Int
// A generic alias at a concrete argument is the argument's
// (`Same<Int>` is `Result<Int, Int>`), and an alias of one type is it.
type Same<T> = Result<T, T>
type Id<T> = T
type IdPair = IdStr Id<Str> | IdInt Id<Int>

//~ error[union-arm-home:foreign-arm]
fn eq(a: Same<Int>, b: Same<Int>) [] -> Bool => a, b { return true }

//--- refused_where_an_arm_is_another_files (6)
// FILE: claims.sv
export provenance qualifier Valid<T> for T

// FILE: json.sv
import claims/

export namespace Parse {
    export struct Number { value: Int }
    export struct ParseError { at: Int }
}
export struct Num { value: Int }
export struct Txt { value: Str }
export struct Nul {}
export type Json = Num | Txt | Nul

export provenance qualifier Good<T> for T
export provenance qualifier Bad<T> for T
export type Parsed = Good Parse.Number | Bad Parse.ParseError
export fn hash(j: Json) [] -> Long => j { return 0L }
// Each named union of the same arms is a type of its own, at home here: a
// clause on one, or a written fn on another, is this file's.
export type Key = Json | Str : Eq<self> by auto/
export type HashedKey = Json | Str : Hashed<self> by auto/
export type Plain = Json | Str
// Through aliases: an alias of one type is that type (`Id<Str>` is `Str`),
// a qualified alias is its qualifier's (`Okish<V>` is `Valid V`, `claims`'),
// and an argument of a concrete type is that type's (`Twice<Str>` holds
// `Good Str`, `std.core.string`'s).
export type Okish<T> = Valid T
export type Wrapped<T> = Wrap (Good T) | Nul
export type Twice<U> = Wrapped<U> | Txt
// The same through an alias of an alias (`Alias<Str>` is `Good Str | Nul`),
// and an alias of an alias of one type (`G<Str>` is `Str`).
export type Alias<T> = Wrapped<T>
export type Id<T> = T
export type G<T> = Id<T>
// A clause on a generic named union is refused at its `by` site too.
//~ error[union-decl:untagged-variable]
//~ error[union-arm-home:by-clause]
export type Opt<T> = T | Nul : Eq<self> by auto/

export fn Json.eq(a: Json, b: Json) [] -> Bool => a, b { return true }
// FILE: main.sv
import json/
type StrOrInt = Str | Int
// A generic alias at a concrete argument is the argument's
// (`Same<Int>` is `Result<Int, Int>`), and an alias of one type is it.
type Same<T> = Result<T, T>
type Id<T> = T
type IdPair = IdStr Id<Str> | IdInt Id<Int>

//~ error[union-arm-home:foreign-arm]
fn eq(a: IdStr Id<Str> | IdInt Id<Int>, b: IdStr Id<Str> | IdInt Id<Int>) [] -> Bool => a, b { return true }

//--- an_imported_named_union_carries_its_operator
// A named union is a type of its own, so its `eq` is its own: a set written
// out in an importing file names the union (it holds the set), and `==` on
// it is the union's.
// FILE: lib.sv
export type StrOrInt = Str | Int : Eq<self> by auto/

// FILE: main.sv
import lib/StrOrInt

fn same(a: Str | Int, b: Str | Int) [] -> Bool => a, b {
    return a == b
}

//--- a_named_unions_operator_from_its_body
// A function in the union's body is the union's own, declared in its file;
// its operands lift into the union as any argument does.
// FILE: lib.sv
export type StrOrInt = Str | Int

export fn StrOrInt.eq(a: StrOrInt, b: StrOrInt) [] -> Bool => a, b { return true }

// FILE: main.sv
import lib/StrOrInt

fn main() [use] {
    use StdConsole()
    let a: StrOrInt = 1
    let b: StrOrInt = "x"
    println("${a == b}")
}

//--- an_unresolved_qualifier_is_reported_once
// A misspelled qualifier is the resolver's error alone: the arm is not
// judged.
struct Nul {}
//~ error[name-resolve:unknown-type]
fn to_str<T>(a: Gdo T | Nul) [] -> Str => a { return "t" }
