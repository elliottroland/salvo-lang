// [comptime-union-flat] [comptime-union-identity] [comptime-union-anonymous] [union-nominal]
// What a stamp at a union sees: the arms as spelled where it is stamped, a
// named union among them one arm, and arms told apart by type.
// A hash value is never printed [cmp-hash-values]; what is printed is
// whether two hashes agree.

//--- cmp_orders_by_the_spelled_order
// `cmp` stamped at `Manual | Imported` and at `Imported | Manual` orders
// the two arms opposite ways; the named `Source` keeps its declared order.
struct Manual : Ordered<self> by auto/ { note: Str }
struct Imported : Ordered<self> by auto/ { feed: Str, n: Int }
type Source = Manual | Imported : Ordered<self> by auto/

fn mi_cmp(a: Manual | Imported, b: Manual | Imported) -> Int by auto/cmp
fn im_cmp(a: Imported | Manual, b: Imported | Manual) -> Int by auto/cmp

fn main() [use] -> None {
    use StdConsole()
    let m: Source = Manual { note: "x" }
    let i: Source = Imported { feed: "f", n: 1 }
    println("source ${cmp(m, i)} ${cmp(i, m)}")
    println("manual first ${mi_cmp(m, i)} ${mi_cmp(i, m)}")
    println("imported first ${im_cmp(m, i)} ${im_cmp(i, m)}")
    println("same arm ${im_cmp(Manual { note: "a" }, Manual { note: "b" })}")
}
//= stdout
//= source -1 1
//= manual first -1 1
//= imported first 1 -1
//= same arm -1

//--- hashes_do_not_depend_on_the_order
// Two spellings of one union hash alike, and two arms with equal payloads
// do not compare equal.
fn h1(value: Str | Int) -> Long by auto/hash
fn h2(value: Int | Str) -> Long by auto/hash
fn e1(a: Str | Int, b: Str | Int) -> Bool by auto/eq
fn e2(a: Int | Str, b: Int | Str) -> Bool by auto/eq

fn main() [use] -> None {
    use StdConsole()
    println("str ${h1("a") == h2("a")}, int ${h1(7) == h2(7)}")
    println("eq ${e1("a", "a")} ${e2("a", "a")} ${e1(1, 1)} ${e2(1, 1)}")
    println("apart ${e1("1", 1)} ${e2(1, "1")}")
}

type StrOrInt = Str | Int
//= stdout
//= str true, int true
//= eq true true true true
//= apart false false

//--- a_named_component_is_one_arm
// `Key = Json | Str` stamps as two arms, `Json` and `Str`, and the `Json` arm
// compares with `Json`'s own `eq` (which says a `Txt` equals a `Nul`), so the
// set holds 2. Spelled out flat, `FlatKey`'s arms each compare with their own
// `eq`, and the set holds 3. Two named unions of the same arms hash apart in
// a stamp that holds both.
struct Num : Hashed<self> by auto/ { value: Int }
struct Txt : Hashed<self> by auto/ { value: Str }
struct Nul : Hashed<self> by auto/ {}
type Json = Num | Txt | Nul

fn eq(a: Json, b: Json) -> Bool {
    return when a {
        is Num a_num {
            if b is Num b_num { a_num.value == b_num.value } else { false }
        }
        is Txt | Nul { b is Txt || b is Nul }
    }
}

fn hash(value: Json) -> Long {
    return when value {
        is Num value_num { hash(value_num.value) }
        is Txt | Nul { 0L }
    }
}

type Key = Json | Str
fn key_eq(a: Key, b: Key) -> Bool by auto/eq
fn key_hash(value: Key) -> Long by auto/hash

type FlatKey = Num | Txt | Nul | Str
fn flat_eq(a: FlatKey, b: FlatKey) -> Bool by auto/eq
fn flat_hash(value: FlatKey) -> Long by auto/hash

comptime fn tags<T is Union>(value: T) [] -> Str => value {
    let out: Mut Str = Mut Str("")
    [for arm in T.arms] {
        string/append(out, "${arm.tag} ")
    }
    return out
}
fn key_tags(value: Key) -> Str by tags

fn main() [use] -> None {
    use StdConsole()
    let keyed: Mut Set<Key>(key_hash, key_eq) = Mut Set(hash = key_hash, eq = key_eq)
    let flat: Mut Set<FlatKey>(flat_hash, flat_eq) = Mut Set(hash = flat_hash, eq = flat_eq)
    let t: Json = Txt { value: "a" }
    let n: Json = Nul {}
    add(keyed, t)
    add(keyed, n)
    add(keyed, "a")
    add(flat, Txt { value: "a" })
    add(flat, Nul {})
    add(flat, "a")
    println("${size(keyed)} ${size(flat)}")
    println("${key_hash("a") == flat_hash("a")} ${key_tags("a")}")
}
//= stdout
//= 2 3
//= true Json Str 

//--- a_union_written_out_has_no_name
// `T.name` is `None` for a union written out.
struct Manual { note: Str }
struct Imported { feed: Str }
type Source = Manual | Imported

comptime fn label<T is Union>(value: T) [] -> Str => value {
    [if T.name is None] {
        return "written out"
    } else {
        return "named ${T.name}"
    }
}

fn label_named(value: Source) -> Str by label
fn label_written(value: Manual | Imported) -> Str by label

fn main() [use] -> None {
    use StdConsole()
    let m = Manual { note: "x" }
    println("${label_named(m)}, ${label_written(m)}")
}
//= stdout
//= named Source, written out

//--- other_unions_written_out
// An optional is a union written out (`Point?` is `Point | None`, `None`
// last as spelled); a literal union alias among the arms is spelled out
// in place for `T.literals`; `T.name` is `None` in a body too; and a
// comptime call stamps at a union written out.
struct Point : Ordered<self> by auto/, Hashed<self> by auto/ { x: Int }

fn opt_cmp(a: Point?, b: Point?) -> Int by auto/cmp
fn opt_eq(a: Point?, b: Point?) -> Bool by auto/eq

type Level = "low" | "high"

comptime fn names<T is Union>(value: T) [] -> Str => value {
    let out: Mut Str = Mut Str("")
    [for lit in T.literals] {
        string/append(out, "${lit.name} ")
    }
    return out
}
fn level_names(value: Level | "mid") -> Str by names

comptime fn title<T is Union>(value: T) [] -> Str => value {
    let n: Str? = T.name
    return n ?: "written out"
}
fn title_written(value: Point | Int) -> Str by title

comptime fn count_arms<T is Union>(value: T) [] -> Int => value {
    let n = 0
    [for arm in T.arms] {
        n = n + 1
    }
    return n
}
comptime fn union_arms<T is Struct>(value: T) [] -> Int => value {
    let total = 0
    [for field in T.fields] {
        [if field.type.kind is Union] {
            total = total + [count_arms(value.[field])]
        }
    }
    return total
}
struct Holder { u: Str | Int | Point, v: Point? }
fn holder_arms(value: Holder) -> Int by union_arms

fn main() [use] -> None {
    use StdConsole()
    let p: Point? = Point { x: 1 }
    let q: Point? = None
    println("${opt_cmp(p, q)} ${opt_cmp(q, p)} ${opt_cmp(q, q)} ${opt_eq(p, p)} ${opt_eq(p, q)}")
    println(level_names("low"))
    println(title_written(1))
    println("${holder_arms(Holder { u: 1, v: None })}")
}

type AnyStrIntPoint = Str | Int | Point
//= stdout
//= -1 1 0 true false
//= low high mid 
//= written out
//= 5

//--- a_component_from_another_file
// A named union declared in another file is one arm, compared by its own
// `eq` and `hash`, declared in its file; its `Num` is that file's, apart from
// this file's own `Num`, and the same type however it is named here (`JNum`),
// so a stamp at a set naming it hashes alike.
import json/Json
import json/Txt
import json/Nul
import json/Num as JNum

struct Num : Hashed<self> by auto/ { other: Int }

type Key = Json | Str | Num
fn key_eq(a: Key, b: Key) -> Bool by auto/eq
fn key_hash(value: Key) -> Long by auto/hash
fn renamed_hash(value: JNum | Txt | Nul | Str) -> Long by auto/hash
fn json_hash(value: Json) -> Long by auto/hash

fn main() [use] -> None {
    use StdConsole()
    let a: Key = Txt { value: "a" }
    let b: Key = Num { other: 1 }
    let c: Key = JNum { value: 1 }
    let d: JNum | Txt | Nul | Str = JNum { value: 1 }
    let j: Json = JNum { value: 1 }
    println("${key_eq(a, a)} ${key_eq(b, b)} ${key_eq(c, c)}")
    println("${key_eq(a, b)} ${key_eq(b, c)} ${key_eq(c, b)}")
    println("renamed ${renamed_hash(d) == json_hash(j)} ${key_hash(c) == key_hash(c)}")
}

type AnyJNumTxtNulStr = JNum | Txt | Nul | Str
// FILE: json.sv
export struct Num : Hashed<self> by auto/ { value: Int }
export struct Txt : Hashed<self> by auto/ { value: Str }
export struct Nul : Hashed<self> by auto/ {}
export type Json = Num | Txt | Nul : Hashed<self> by auto/
//= stdout
//= true true true
//= false false false
//= renamed true true
