// what crosses the platform boundary
//
// Compile-and-run data ([test-run-data]), moved from the CLI's run and
// platform tests. Each program's platform files are the skeletons
// `salvo platform generate` writes, their stubs implemented; that the
// skeletons say what they do stays with the CLI's platform tests.

// [platform-fn] [platform-handler] Implementation files: `platform fn`s (a
// field read, a struct built from host values, a union answered through its
// arm, a list of structs) and a platform handler with constructor
// parameters whose class keeps its own state. The program calls each fn's
// wrapper (`shoutPlatform_` / `shout_platform_`), which calls the
// implementation by its real name.
//--- platform_fns_and_handlers
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;
use crate::unions::*;

pub fn shout(g: &Greeting) -> String {
    if g.loud { format!("{}!", g.text.to_uppercase()) } else { g.text.clone() }
}

pub fn make(text: &str) -> Greeting {
    Greeting { text: text.to_string(), loud: true }
}

pub fn parse(s: &str) -> crate::std_core_result::Result<i32, String> {
    match s.parse::<i32>() {
        Ok(n) => crate::std_core_result::Result::Ok(n),
        Err(_) => crate::std_core_result::Result::Err(format!("not a number: {s}")),
    }
}

pub fn describe_attrs(attrs: &Vec<Attr>) -> String {
    attrs
        .iter()
        .map(|a| format!("{}={}", a.data_type, a.string_value.clone().unwrap_or("-".to_string())))
        .collect::<Vec<_>>()
        .join(", ")
}

pub struct HostCounter {
    at: i32,
}

impl HostCounter {
    pub fn new(start: i32) -> Self {
        Self { at: start }
    }
}

impl crate::CounterPlatform for HostCounter {
    fn next(&mut self, step: i32) -> i32 {
        self.at += step;
        self.at
    }
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*

fun shout(g: Greeting): String = if (g.loud) g.text.uppercase() + "!" else g.text

fun make(text: String): Greeting = Greeting(text = text, loud = true)

fun parse(s: String): salvo.std.core.result.Result<Int, String> {
    val n = s.toIntOrNull() ?: return Parse.err("not a number: $s")
    return Parse.ok(n)
}

fun describeAttrs(attrs: List<Attr>): String =
    attrs.joinToString(", ") { "${it.dataType}=${it.stringValue ?: "-"}" }

class HostCounter(start: Int) : CounterPlatform {
    private var at = start
    override fun next(step: Int): Int {
        at += step
        return at
    }
}
// FILE: main.sv
struct Greeting { text: Str, loud: Bool }
struct Attr { data_type: Str, string_value: Str? = None }

platform fn shout(g: Greeting) [] -> Str => g
platform fn make(text: Str) [] -> Greeting => text
platform fn parse(s: Str) [] -> Result<Int, Str> => s
platform fn describe_attrs(attrs: List<Attr>) [] -> Str => attrs

effect Counter {
    fn next(step: Int) -> Int => step
}

platform handler HostCounter(start: Int) for Counter

fn describe(r: Result<Int, Str>) [] -> Str => r {
    when r {
        is Ok { return "ok ${r :: -Ok}" }
        is Err { return "err ${r :: -Err}" }
    }
}

fn main() [use] {
    use StdConsole()
    use HostCounter(10)
    println(shout(make("hello")))
    println(shout(Greeting { text: "quiet", loud: false }))
    println(describe(parse("42")))
    println(describe(parse("x")))
    println("${next(5)} ${next(1)}")
    println(describe_attrs(List(Attr { data_type: "String", string_value: "hi" }, Attr { data_type: "Number" })))
}
//= stdout
//= HELLO!
//= quiet
//= ok 42
//= err not a number: x
//= 15 16
//= String=hi, Number=-

// [platform-never] A platform fn and a platform handler member answering
// `Never` are `-> !` / `: Nothing` on the host side, so a host body that
// returns is the host compiler's error, not a silent fall-through; a host
// that exits is the program's end.
//--- a_platform_member_answering_never_ends_the_program
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn bail(why: &str) -> ! { eprintln!("{why}"); std::process::exit(3) }

pub struct HostStop;
impl HostStop { pub fn new() -> Self { HostStop } }
impl crate::StopPlatform for HostStop {
    fn halt(&mut self, _why: &str) -> ! { std::process::exit(4) }
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*

fun bail(why: String): Nothing { System.err.println(why); kotlin.system.exitProcess(3) }

class HostStop : StopPlatform {
    override fun halt(why: String): Nothing = kotlin.system.exitProcess(4)
}
// FILE: main.sv
effect Stop {
    fn halt(why: Str) [] -> Never => why
}

platform handler HostStop() for Stop

platform fn bail(why: Str) [] -> Never => why

fn main() [use] {
    use StdConsole()
    use HostStop()
    println("before")
    if size("x") > 5 {
        halt("never")
    }
    bail("stop")
}
//= exit 3
//= stderr
//= stop
//= stdout
//= before

// [platform-type] Platform types, declared in a module of their own: a copy
// of a plain handle shares the host object, a linear `canbe Mut` one is
// mutated through a `Mut` parameter and consumed by its closer, and a
// handle travels to an actor.
//--- platform_types
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/host.rs
use crate::*;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Tally {
    n: Arc<Mutex<i32>>,
}

#[derive(Clone)]
pub struct Shared {}

pub struct Cursor {
    at: i32,
}

crate::lent::lent_by_clone!([] Tally, [] Shared);
crate::lent::lent_by_ref!([] Cursor);

pub fn new_tally(start: i32) -> Tally {
    Tally { n: Arc::new(Mutex::new(start)) }
}

pub fn bump(t: &Tally) -> i32 {
    let mut n = t.n.lock().unwrap();
    *n += 1;
    *n
}

pub fn new_shared() -> Shared {
    Shared {}
}

pub fn label(_s: &Shared) -> String {
    "shared".to_string()
}

pub fn open_cursor(n: i32) -> Cursor {
    Cursor { at: n }
}

pub fn step(c: &mut Cursor) -> i32 {
    c.at += 1;
    c.at
}

pub fn close(c: Cursor) {
    let _ = c;
}
// FILE: platform/host.kt
package salvo.platform.host

import salvo.host.*

class Tally(var n: Int)
class Shared
class Cursor(var at: Int)

fun newTally(start: Int): Tally = Tally(start)
fun bump(t: Tally): Int = synchronized(t) { t.n += 1; t.n }
fun newShared(): Shared = Shared()
fun label(s: Shared): String = "shared"
fun openCursor(n: Int): Cursor = Cursor(n)
fun step(c: Cursor): Int { c.at += 1; return c.at }
fun close(c: Cursor) {}
// FILE: host.sv
// A counter living in the host.
export platform type Tally
export threadsafe platform type Shared
export linear platform type Cursor canbe Mut

export platform fn new_tally(start: Int) [] -> Tally => start
export platform fn bump(t: Tally) [] -> Int => t
export platform fn new_shared() [] -> Shared
export platform fn label(s: Shared) [] -> Str => s
export platform fn open_cursor(n: Int) [] -> Mut Cursor => n
export platform fn step(c: Mut Cursor) [] -> Int => c: Mut
export platform fn close(c: Cursor) [] -> None => !c
// FILE: main.sv
import host

actor effect Holder {
    send fn hold(t: Tally, done: Reply<Int>) => !t, !done
}

handler Holding() for Ordered Holder {
    mailbox { capacity: 4 }
    send fn hold(t: Tally, done: Reply<Int>) {
        done.send(bump(t))
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let t = new_tally(10)
    let u = copy(t)
    println("${bump(t)} ${bump(u)}")
    println(label(new_shared()))
    let c = open_cursor(3)
    println("${step(c)} ${step(c)}")
    close(c)
    let h = spawn Holding() on pool(1)
    let got = waitfor done: Reply<Int> { h.hold(t, done) }
    println("held ${got}")
}
//= stdout
//= 11 12
//= shared
//= 4 5
//= held 13

// [platform-fn-value] Function values at the boundary: a platform fn taking
// an effect-free callback (a plain one, called twice, and a `once` one,
// consumed), one catching a fault the callback raises, and a platform
// handler member taking a callback — which on Rust is `&mut dyn FnMut`,
// since an effect trait is used as `dyn`.
//--- function_values_cross_the_platform_boundary
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/host.rs
use crate::host::*;

pub fn call(body: impl FnOnce() -> String) -> String {
    body()
}

pub fn twice(f: &mut impl FnMut(i32) -> i32, x: i32) -> i32 {
    let y = f(x);
    f(y)
}

pub fn run_guarded(body: impl FnOnce()) -> Option<String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(()) => None,
        Err(e) => Some(e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "fault".into())),
    }
}

pub struct HostApply {
}

impl HostApply {
    pub fn new() -> Self {
        Self { }
    }
}

impl crate::host::ApplyPlatform for HostApply {
    fn apply(&mut self, f: &mut dyn FnMut(i32) -> i32, x: i32) -> i32 {
        f(x)
    }
}
// FILE: platform/host.kt
package salvo.platform.host

import salvo.host.*

fun call(body: () -> String): String = body()
fun twice(f: (Int) -> Int, x: Int): Int = f(f(x))
fun runGuarded(body: () -> Unit): String? = try { body(); null } catch (t: Throwable) { t.message ?: "fault" }

class HostApply : ApplyPlatform {
    override fun apply(f: (Int) -> Int, x: Int): Int {
        return f(x)
    }
}
// FILE: host.sv
export platform fn call(body: once () -> Str) [] -> Str => !body
export platform fn twice(f: (n: Int) -> Int, x: Int) [] -> Int => f, x
export platform fn run_guarded(body: once () -> None) [] -> Str? => !body

export effect Apply {
    fn apply(f: (n: Int) -> Int, x: Int) -> Int => f, x
}

export platform handler HostApply() for Apply
// FILE: main.sv
import host

fn main() [use] {
    use StdConsole()
    let k = 5
    println("${twice((n) -> n + k, 1)}")
    let label = "late"
    println(call(() -> "${label} ran"))
    let why = run_guarded(() -> {
        let xs: List<Int> = List<Int>()
        let _x = get(xs, 3) ?: unreachable!()
    })
    println("faulted: ${!(why is None)}")
    println("${run_guarded(() -> {}) is None}")
    use HostApply()
    println("${apply((n) -> n * k, 2)}")
}
//= stdout
//= 11
//= late ran
//= faulted: true
//= true
//= 10

// [platform-fn-value] A platform fn that **keeps** a fn value (`=> !hook`
// on a plain fn type) takes a named top-level fn: the host stores it and
// calls it later, from another call. Rust's host holds a `fn` pointer;
// Kotlin's its own fn type.
//--- a_platform_fn_keeps_a_named_fn
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/host.rs
use std::sync::Mutex;

static HOOK: Mutex<Option<fn(i32, &str) -> String>> = Mutex::new(None);

pub fn keep(hook: fn(i32, &str) -> String) {
    *HOOK.lock().unwrap() = Some(hook);
}

pub fn fire(n: i32) -> String {
    let hook = HOOK.lock().unwrap().expect("kept");
    std::thread::spawn(move || hook(n, &"fired".to_string())).join().unwrap()
}
// FILE: platform/host.kt
package salvo.platform.host

private var hook: ((Int, String) -> String)? = null

fun keep(hook: (Int, String) -> String) {
    salvo.platform.host.hook = hook
}

fun fire(n: Int): String = hook!!(n, "fired")
// FILE: host.sv
export platform fn keep(hook: (n: Int, label: Str) -> Str) [] -> None => !hook
export platform fn fire(n: Int) [] -> Str => n
// FILE: main.sv
import host

fn shout(n: Int, label: Str) [] -> Str => n, label {
    return "${label} ${n * 2}"
}

fn main() [use] {
    use StdConsole()
    keep(shout)
    println(fire(4))
    println(fire(5))
}
//= stdout
//= fired 8
//= fired 10

// [platform-iterable] A customer's `iterable platform type`: a `for` over a
// value loops over the host's `each`, and a generic fn walking it through
// `Iter<self, BagIter, Int>` gets the Salvo pass — the two agreeing on the
// elements.
//--- an_iterable_platform_type_loops_over_its_hosts_each
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/host.rs
use crate::host::*;

#[derive(Clone)]
pub struct Bag {
    items: Vec<i32>,
}
crate::lent::lent_by_clone!([] Bag);

pub fn bag_of(a: i32, b: i32) -> Bag {
    Bag { items: vec![a, b] }
}

pub fn bag_size(b: &Bag) -> i32 {
    b.items.len() as i32
}

pub fn bag_at(b: &Bag, i: i32) -> i32 {
    b.items[i as usize]
}

pub fn each(x: &Bag) -> impl Iterator<Item = i32> + '_ {
    x.items.iter().copied()
}
// FILE: platform/host.kt
package salvo.platform.host

import salvo.host.*

class Bag(val items: List<Int>)

fun bagOf(a: Int, b: Int): Bag = Bag(listOf(a, b))
fun bagSize(b: Bag): Int = b.items.size
fun bagAt(b: Bag, i: Int): Int = b.items[i]

fun each(x: Bag): Iterable<Int> = x.items
// FILE: host.sv
export iterable platform type Bag : Iter<self, BagIter, Int>
export platform fn bag_of(a: Int, b: Int) [] -> Bag
export platform fn bag_size(b: Bag) [] -> Int => b
export platform fn bag_at(b: Bag, i: Int) [] -> Int => b

export iter fn iter(b: Bag) -> Emitted Int | Finished {
    state BagIter {
        at: Int = 0
    }
    if at >= bag_size(b) {
        return finished()
    }
    at = at + 1
    return emitted(bag_at(b, at - 1))
}
// FILE: main.sv
import host

fn main() [use] {
    use StdConsole()
    let b = bag_of(3, 4)
    for x in b {
        println("each ${x}")
    }
    println("pass ${to_list(iter(b))}")
}
//= stdout
//= each 3
//= each 4
//= pass [3, 4]

// [platform-iterable] Two iterable platform types in one module: each one's
// host loop carries its name in snake case (`each_bag`, `each_sack`; Kotlin
// `eachBag`, `eachSack`), since one Rust host file holds one `each`.
//--- two_iterable_platform_types_in_one_module
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/host.rs
use crate::host::*;

#[derive(Clone)]
pub struct Bag {
    items: Vec<i32>,
}

#[derive(Clone)]
pub struct Sack {
    items: Vec<i32>,
}
crate::lent::lent_by_clone!([] Bag, [] Sack);

pub fn bag_of(a: i32, b: i32) -> Bag {
    Bag { items: vec![a, b] }
}

pub fn sack_of(a: i32) -> Sack {
    Sack { items: vec![a, a * 10] }
}

pub fn bag_size(b: &Bag) -> i32 {
    b.items.len() as i32
}

pub fn sack_size(s: &Sack) -> i32 {
    s.items.len() as i32
}

pub fn each_bag(x: &Bag) -> impl Iterator<Item = i32> + '_ {
    x.items.iter().copied()
}

pub fn each_sack(x: &Sack) -> impl Iterator<Item = i32> + '_ {
    x.items.iter().copied()
}
// FILE: platform/host.kt
package salvo.platform.host

import salvo.host.*

class Bag(val items: List<Int>)
class Sack(val items: List<Int>)

fun bagOf(a: Int, b: Int): Bag = Bag(listOf(a, b))
fun sackOf(a: Int): Sack = Sack(listOf(a, a * 10))
fun bagSize(b: Bag): Int = b.items.size
fun sackSize(s: Sack): Int = s.items.size

fun eachBag(x: Bag): Iterable<Int> = x.items
fun eachSack(x: Sack): Iterable<Int> = x.items
// FILE: host.sv
export iterable platform type Bag : Iter<self, BagIter, Int>
export iterable platform type Sack : Iter<self, SackIter, Int>
export platform fn bag_of(a: Int, b: Int) [] -> Bag
export platform fn sack_of(a: Int) [] -> Sack
export platform fn bag_size(b: Bag) [] -> Int => b
export platform fn sack_size(s: Sack) [] -> Int => s

export iter fn iter(b: Bag) -> Emitted Int | Finished {
    state BagIter {
        at: Int = 0
    }
    if at >= bag_size(b) {
        return finished()
    }
    at = at + 1
    return emitted(at)
}

export iter fn iter(s: Sack) -> Emitted Int | Finished {
    state SackIter {
        at: Int = 0
    }
    if at >= sack_size(s) {
        return finished()
    }
    at = at + 1
    return emitted(at)
}
// FILE: main.sv
import host

fn main() [use] {
    use StdConsole()
    let b = bag_of(3, 4)
    for x in b {
        println("bag ${x}")
    }
    let s = sack_of(5)
    for x in s {
        println("sack ${x}")
    }
}
//= stdout
//= bag 3
//= bag 4
//= sack 5
//= sack 50

// [platform-generic] [rs-host-abi] Generic platform types and fns: the host
// stores, moves and hands back an opaque `T canbe linear`, bound on Rust as a
// Salvo fn's `T canbe linear` is (not at all: no `Clone`, as it may only move
// one, and no `Send + 'static`, which only std's runtime asks for) — so a
// linear `T` travels through it, and so does a borrow of the caller's places.
//--- generic_platform_types_and_fns
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/host.rs
use crate::*;

pub struct Cell<T> {
    v: T,
}
crate::lent::lent_by_ref!([T] Cell<T>);

pub fn cell_of<T>(v: T) -> Cell<T> {
    Cell { v }
}

pub fn take<T>(c: Cell<T>) -> T {
    c.v
}

pub fn same<T>(v: T) -> T {
    v
}
// FILE: platform/host.kt
package salvo.platform.host

import salvo.host.*

class Cell<T>(val v: T)

fun <T> cellOf(v: T): Cell<T> = Cell(v)
fun <T> take(c: Cell<T>): T = c.v
fun <T> same(v: T): T = v
// FILE: host.sv
export linear platform type Cell<T canbe linear>

export platform fn cell_of<T canbe linear>(v: T) [] -> Cell<T> => !v
export platform fn take<T canbe linear>(c: Cell<T>) [] -> T => !c
export platform fn same<T canbe linear>(v: T) [] -> T => !v
// FILE: main.sv
import host

struct Point { x: Int, y: Int }

fn main() [use] {
    use StdConsole()
    let c = cell_of("hi")
    println(take(c))
    let p: Point = take(cell_of(Point { x: 1, y: 2 }))
    println("${p.x} ${p.y}")
    let n: Int = same(7)
    println("${n}")
    let ps = List(Point { x: 3, y: 4 }, Point { x: 5, y: 6 })
    let q = get(ps, 1) ?: return
    let r = same(q)
    let o = get(ps, 0) ?: return
    println("${r.x} ${same(o).y}")
    tickets()
}

linear struct Ticket { id: Int }

fn redeem(t: Ticket) [Console] -> None => !t {
    println("redeemed ${t.id}")
}

fn tickets() [Console] -> None {
    let back: Ticket = take(cell_of(same(Ticket { id: 9 })))
    redeem(back)
}
//= stdout
//= hi
//= 1 2
//= 7
//= 5 4
//= redeemed 9

// [rs-host-abi] [rs-path] A host locator into a map answers its entry's
// slot: here a key's place, read through the map's `slot_key` on Rust
// (refused where the map's values hold the key's type too, Rust emit data
// `platform/std_hosts.sv`).
//--- a_host_locator_answers_a_map_keys_place
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn first_key<K: Clone, V: Clone>(m: &crate::std_core_map::Map<K, V>) -> Option<usize> {
    if crate::platform_std_core_map::size(m) > 0 { Some(0) } else { None }
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*
fun <K, V> firstKey(m: salvo.platform.std.core.map.Map<K, V>): K? = m.firstOrNull()?.first
// FILE: main.sv
platform fn first_key<K !canbe Mut, V>(m: Map<K, V>) [] -> (K in m)? => m

fn main() [use] {
    use StdConsole()
    let a = Map("x": 1, "y": 2)
    println(first_key(a) ?: "-")
    let b = Map(1: "two")
    println("${first_key(b) ?: 0}")
    let none: Map<Str, Int> = Map()
    println(first_key(none) ?: "-")
}
//= stdout
//= x
//= 1
//= -

// [platform-reply] A platform member that takes a `Reply` returns at once
// and completes the reply later from a host thread: `.hosted()` takes the
// token, `send` completes it. Two continuations — a `waitfor` in `main`,
// and a free `send fn` whose own answer `main` waits on.
//--- a_host_thread_completes_a_reply
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub struct HostSlow {
}

impl HostSlow {
    pub fn new() -> Self {
        Self { }
    }
}

impl crate::SlowPlatformSync for HostSlow {
    fn later(&self, n: i32, done: crate::scheduler::SalvoReply) {
        let done = done.hosted();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            if n >= 0 { done.send(n + 1) } else { drop(done) }
        });
    }
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*

class HostSlow : SlowPlatform {
    override fun later(n: Int, done: salvo.SalvoReply) {
        val host = done.hosted()
        Thread { Thread.sleep(50); host.send(n + 1) }.start()
    }
}
// FILE: main.sv
effect Slow {
    fn later(n: Int, done: Reply<Int>) [] -> None => !n, !done
}

threadsafe platform handler HostSlow for Slow

send fn labelled(label: Str, out: Reply<Str>, n: Int) => !label, !out, !n {
    out.send("${label} ${n}")
}

fn main() [use] {
    use StdConsole()
    use HostSlow()
    let n = waitfor done: Reply<Int> {
        later(41, done)
    }
    println("waited for ${n}")
    let line = waitfor out: Reply<Str> {
        later(1, replyto labelled("continued with", out))
    }
    println(line)
}
//= stdout
//= waited for 42
//= continued with 2

// [platform-reply] On Rust, a host reply dropped unsent reaches the fault
// sink and the waiter reports its deadlock instead of hanging. Rust only:
// the JVM cannot see a drop, so Kotlin's waiter would wait for ever.
//--- a_host_reply_dropped_unsent_is_reported
// BACKENDS: rust
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub struct HostSlow {
}

impl HostSlow {
    pub fn new() -> Self {
        Self { }
    }
}

impl crate::SlowPlatformSync for HostSlow {
    fn later(&self, n: i32, done: crate::scheduler::SalvoReply) {
        let done = done.hosted();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            if n >= 0 { done.send(n + 1) } else { drop(done) }
        });
    }
}
// FILE: main.sv
effect Slow {
    fn later(n: Int, done: Reply<Int>) [] -> None => !n, !done
}

threadsafe platform handler HostSlow for Slow

send fn labelled(label: Str, out: Reply<Str>, n: Int) => !label, !out, !n {
    out.send("${label} ${n}")
}

fn main() [use] {
    use StdConsole()
    use HostSlow()
    let n = waitfor done: Reply<Int> {
        later(-1, done)
    }
    println("waited for ${n}")
    let line = waitfor out: Reply<Str> {
        later(1, replyto labelled("continued with", out))
    }
    println(line)
}
//= trap deadlock: nothing can run while main waits
//= stderr
//= salvo: a host reply was dropped without being sent [platform-reply]
//= salvo: deadlock: nothing can run while main waits

//--- a_platform_fn_answers_a_projection
// [platform-proj] A projection written in a platform signature is fine
// where it is into a value of a platform type the host represents: a
// `&str` borrowed from `s` on Rust.
platform fn tail(s: Str) [] -> Str in s => s

fn main() [use] {
    use StdConsole()
    let word = "inside"
    println(tail(word))
}
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn tail(s: &str) -> &str {
    &s[1..]
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*

fun tail(s: String): String {
    return s.substring(1)
}
//= stdout
//= nside

// [platform-proj] [rs-host-abi] A platform fn gets the Rust ABI a Salvo fn
// of its signature gets, and its host is trusted. Unslotted (`each_of`), a
// list of places reaches the host as positions and each callback over them
// is built at the call over the caller's root. Slotted (`count`,
// `tally_by`), the host takes the group's root last and resolves each
// element through `Proj` (`E` is the element its callbacks see); Kotlin
// hands both the element references. A projection given to a plain
// parameter is materialized. std's `sort` over places sorts the places
// (`cmp` reads each as its value), and a write through the sorted list
// lands in `squad`.
//--- a_generic_host_holds_places_and_its_callbacks_see_the_elements
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;
use crate::seq::Proj;

pub fn count<T, R: ?Sized>(xs: &Vec<T>, _root: &R) -> i32 {
    xs.len() as i32
}
pub fn tally_by<T: Proj<R, E>, R: ?Sized, E: ?Sized>(xs: &Vec<T>, weight: &mut dyn FnMut(&E) -> i32, root: &R) -> i32 {
    xs.iter().map(|x| weight(x.elem(root))).sum()
}
pub fn each_of<'i, T: crate::lent::LentMut + 'i>(xs: &mut Vec<T>, f: &'i mut dyn FnMut(crate::lent::Mut<'_, T>)) {
    for x in xs.iter_mut() {
        f(crate::lent::LentMutAt::lend_mut(x))
    }
}
pub fn shown(f: &Fighter) -> i32 {
    f.hp
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*
fun<T> count(xs: List<T>): Int = xs.size
fun<T> tallyBy(xs: List<T>, weight: (T) -> Int): Int = xs.sumOf { weight(it) }
fun<T> eachOf(xs: List<T>, f: (T) -> Unit) {
    for (x in xs) f(x)
}
fun shown(f: Fighter): Int = f.hp
// FILE: main.sv
struct Fighter : Ordered<self> by auto canbe Mut { hp: Int }

platform fn count<T>(xs: List<T in ?root>) [] -> Int => xs
platform fn tally_by<T>(xs: List<T in ?root>, weight: (x: T) -> Int) [] -> Int => xs, weight
platform fn each_of<T>(xs: List<Mut T>, f: (x: Mut T) -> None) [] -> None => xs, f
platform fn shown(f: Fighter) [] -> Int => f

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 }, Mut Fighter { hp: 1 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    println(count(hurt))
    println(tally_by(hurt, (f) -> f.hp))
    let p = get(hurt, 0) ?: return
    println(shown(p))
    each_of(hurt, (f) -> { f.hp = f.hp + 1 })
    println(get(squad, 0)?.hp ?: 0)
    let s = sort(filter(squad, (f) -> f.hp < 9))
    for f in s {
        println("${f.hp} at ${binary_search(s, f) ?: -1}")
    }
    for f in s {
        f.hp = f.hp * 10
    }
    println("${get(squad, 0)?.hp ?: 0} ${get(squad, 2)?.hp ?: 0}")
}
//= stdout
//= 2
//= 4
//= 3
//= 4
//= 2 at 0
//= 4 at 1
//= 40 20

// [rs-host-abi] [rs-generic-proj] An unslotted generic host answering one
// of its elements (`T?`): over owned elements the host clones the one it
// picks (its `T` is bound `Clone`, as a Salvo fn's is); over places it is
// handed positions and answers one, which the caller binds as a handle into
// `squad` (a write through it lands there); over read-only places it is
// handed the borrows. The callbacks are built at the call over the caller's
// root. std's `remove_first` over a list of places answers a position the
// same way.
//--- a_generic_host_answers_one_of_its_elements
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn heaviest<'i, T: Clone + crate::lent::Lent + 'i>(xs: &Vec<T>, weight: &'i mut dyn FnMut(crate::lent::Ref<'_, T>) -> i32) -> Option<T> {
    let mut best: Option<(&T, i32)> = None;
    for x in xs {
        let k = weight(crate::lent::LentAt::lend(x));
        if best.map_or(true, |(_, w)| k > w) {
            best = Some((x, k));
        }
    }
    best.map(|(x, _)| x.clone())
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*
fun <T> heaviest(xs: List<T>, weight: (T) -> Int): T? = xs.maxByOrNull { weight(it) }
// FILE: main.sv
struct Fighter canbe Mut { hp: Int }

platform fn heaviest<T>(xs: List<T>, weight: (x: T) -> Int) [] -> T? => xs, weight

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 }, Mut Fighter { hp: 1 }, Mut Fighter { hp: 4 })
    let owned = List(Fighter { hp: 2 }, Fighter { hp: 7 })
    println((heaviest(owned, (f) -> f.hp) ?: Fighter { hp: 0 }).hp)
    let hurt = filter(squad, (f) -> f.hp < 5)
    let h = heaviest(hurt, (f) -> f.hp) ?: return
    h.hp = 77
    println(get(squad, 3)?.hp ?: 0)
    let words = List("a", "abc", "ab")
    let long = filter(words, (w) -> size(w) > 1)
    println(heaviest(long, size) ?: "")
    let p = remove_first(hurt) ?: return
    p.hp = 5
    println("${get(squad, 0)?.hp ?: 0} ${size(hurt)}")
}
//= stdout
//= 7
//= 77
//= abc
//= 5 2

// [rs-host-abi] std's host fns with callbacks (`sort_by`, `search_sorted_by`,
// the set's and map's `?hash`/`?eq`) are rendered by the ordinary rule: over
// owned elements, over positions (`sort(hurt)`'s callbacks are built at the
// call over `squad`) and over read-only places (the borrows).
//--- std_host_fns_with_callbacks_over_places
struct Fighter : Ordered<self> by auto canbe Mut { hp: Int }

fn hp_read(f: Fighter) -> Int {
    return f.hp
}

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 }, Mut Fighter { hp: 1 }, Mut Fighter { hp: 4 })
    let owned = List(Fighter { hp: 5 }, Fighter { hp: 2 })
    let so = sort(owned)
    let top = get(so, 0) ?: Fighter { hp: 0 }
    println("${hp_read(top) over *} ${binary_search(so, Fighter { hp: 5 }) ?: -1}")
    let hurt = filter(squad, (f) -> f.hp < 5)
    let live = mut_sort(hurt)
    for f in live {
        println("${f.hp} at ${binary_search(live, f) ?: -1}")
    }
    for f in live {
        f.hp = f.hp + 100
    }
    println("${get(squad, 0)?.hp ?: 0} ${get(squad, 1)?.hp ?: 0}")
    let words = List("pear", "fig", "apple", "fig")
    let long = filter(words, (w) -> size(w) > 2)
    let sw = sort(long)
    for w in sw {
        println(w)
    }
    println(binary_search(sw, "fig") ?: -1)
    let seen = to_set(long)
    println("${size(seen)} ${contains(seen, "fig")} ${contains(seen, "kiwi")}")
    let m = to_map(List(("a", 1), ("b", 2)))
    println(get(m, "b") ?: 0)
}
//= stdout
//= 2 1
//= 1 at 0
//= 3 at 1
//= 4 at 2
//= 103 9
//= apple
//= fig
//= fig
//= pear
//= 1
//= 3 true false
//= 2

// [platform-proj] A host over projections of a concrete type inside a
// parameter's type is read as a Salvo fn of its signature: Kotlin hands it
// the element references. Kotlin only: on Rust it is
// `rs-host-abi:concrete-element` (the Rust backend's emit data).
//--- a_host_over_places_of_a_concrete_type
// BACKENDS: kotlin
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*
fun totalHp(xs: List<Soldier>): Int = xs.sumOf { it.hp }
// FILE: main.sv
struct Soldier canbe Mut { hp: Int }

platform fn total_hp(xs: List<Soldier in ?r>) [] -> Int => xs

fn main() [use] {
    use StdConsole()
    let squad = List(Soldier { hp: 3 }, Soldier { hp: 9 }, Soldier { hp: 1 })
    println(total_hp(filter(squad, (u) -> u.hp < 5)))
    println(total_hp(List(Soldier { hp: 7 })))
}
//= stdout
//= 4
//= 7

// [platform-proj] [rs-host-abi] Host locators answer what the backend
// answers for a Salvo locator of their signature: over a list of a concrete
// element, the index (`pick`); over a `List<T>`, the `Placed` place
// (`T::place_in(xs, i)`: over a list of places it is the stored position,
// so a write through it lands in `squad`); into a struct, the path, a
// generated enum with one variant per way named after the field path
// (`Captain`, `Bench(usize)`); a read-only `Str in b` stays a borrow.
// Kotlin's host answers the element itself.
//--- a_host_locator_answers_the_place
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn pick(units: &Vec<crate::Fighter>, i: i32) -> Option<usize> {
    if i >= 0 && (i as usize) < units.len() { Some(i as usize) } else { None }
}
pub fn final_of<T: Clone + crate::seq::Placed<M>, M>(xs: &Vec<T>) -> Option<T::Place<usize>> {
    if xs.is_empty() { None } else { Some(T::place_in(xs, xs.len() - 1)) }
}
pub fn best(t: &crate::Team, i: i32) -> crate::__Proj_Team__Fighter_ {
    if i >= 0 && (i as usize) < t.bench.len() { crate::__Proj_Team__Fighter_::Bench(i as usize) } else { crate::__Proj_Team__Fighter_::Captain }
}
pub fn tail(b: &crate::Label) -> &str {
    &b.text[1..]
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*
fun pick(units: List<Fighter>, i: Int): Fighter? = units.getOrNull(i)
fun<T> finalOf(xs: List<T>): T? = xs.lastOrNull()
fun best(t: Team, i: Int): Fighter = t.bench.getOrNull(i) ?: t.captain
fun tail(b: Label): String = b.text.substring(1)
// FILE: main.sv
struct Fighter canbe Mut { hp: Int }
struct Team canbe Mut { captain: Mut Fighter, bench: Mut List<Mut Fighter> }
struct Label { text: Str }

platform fn pick(units: List<Mut Fighter>, i: Int) [] -> (Mut Fighter in units)? => units, i
platform fn final_of<T>(xs: List<T>) [] -> (T in xs)? => xs
platform fn best(t: Team, i: Int) [] -> Mut Fighter in t => t, i
platform fn tail(b: Label) [] -> Str in b => b

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 }, Mut Fighter { hp: 1 })
    let p = pick(squad, 1) ?: return
    p.hp = 10
    let hurt = filter(squad, (f) -> f.hp < 5)
    let l = final_of(hurt) ?: return
    l.hp = l.hp + 10
    let o = final_of(squad) ?: return
    println("${get(squad, 1)?.hp ?: 0} ${get(squad, 2)?.hp ?: 0} ${o.hp}")
    let t = Mut Team { captain: Mut Fighter { hp: 1 }, bench: Mut List(Mut Fighter { hp: 2 }) }
    let b = best(t, 0)
    b.hp = 20
    let c = best(t, 5)
    c.hp = 30
    println("${t.captain.hp} ${get(t.bench, 0)?.hp ?: 0}")
    println(tail(Label { text: "inside" }))
}
//= stdout
//= 10 11 11
//= 30 20
//= nside

// [rs-host-abi] [proj-anchor] A host taking a handle parameter
// (`a: Mut Fighter in t`) is handed it as a Salvo fn is: on Rust the
// path in its container, the generated enum into a struct and the index
// into a list, under the parameter's own name; on Kotlin the element. A
// callback calling a Salvo fn still answers a position (`heaviest(hurt,
// (f) -> weight_of(f))`), and over an owned list of `Mut` elements the
// answer is a copy on both backends (a write through it leaves `squad`).
//--- a_host_takes_a_handle_and_its_callbacks_call_salvo_fns
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn heaviest<'i, T: Clone + crate::lent::Lent + 'i>(xs: &Vec<T>, weight: &'i mut dyn FnMut(crate::lent::Ref<'_, T>) -> i32) -> Option<T> {
    let mut best: Option<(&T, i32)> = None;
    for x in xs {
        let k = weight(crate::lent::LentAt::lend(x));
        if best.map_or(true, |(_, w)| k > w) {
            best = Some((x, k));
        }
    }
    best.map(|(x, _)| x.clone())
}

pub fn bump(t: &mut crate::Team, a: crate::__Proj_Team__Fighter_) {
    let f = match a {
        crate::__Proj_Team__Fighter_::Captain => &mut t.captain,
        crate::__Proj_Team__Fighter_::Bench(i) => &mut t.bench[i],
    };
    f.hp += 100;
}

pub fn bump_at(xs: &mut Vec<crate::Fighter>, a: usize) {
    xs[a].hp += 100;
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.main.*
fun <T> heaviest(xs: List<T>, weight: (T) -> Int): T? = xs.maxByOrNull { weight(it) }
fun bump(t: Team, a: Fighter) { a.hp += 100 }
fun bumpAt(xs: List<Fighter>, a: Fighter) { a.hp += 100 }
// FILE: main.sv
struct Fighter canbe Mut { hp: Int }
struct Team canbe Mut { captain: Mut Fighter, bench: Mut List<Mut Fighter> }

platform fn heaviest<T>(xs: List<T>, weight: (x: T) -> Int) [] -> T? => xs, weight
platform fn bump(t: Mut Team, a: Mut Fighter in t) [] -> None => t, a
platform fn bump_at(xs: List<Mut Fighter>, a: Mut Fighter in xs) [] -> None => xs, a

fn cap(t: Team) -> Mut Fighter in t => t {
    return t.captain
}

fn weight_of(f: Fighter) -> Int {
    return f.hp * 2
}

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 }, Mut Fighter { hp: 1 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    let h = heaviest(hurt, (f) -> weight_of(f)) ?: return
    h.hp = 50
    println(get(squad, 0)?.hp ?: 0)
    let o = heaviest(squad, (f) -> f.hp) ?: return
    o.hp = 60
    println(get(squad, 1)?.hp ?: 0)
    let t = Mut Team { captain: Mut Fighter { hp: 1 }, bench: Mut List(Mut Fighter { hp: 2 }) }
    bump(t, cap(t))
    let g = get(squad, 2) ?: return
    bump_at(squad, g)
    println(get(squad, 2)?.hp ?: 0)
    println(t.captain.hp)
}
//= stdout
//= 50
//= 9
//= 101
//= 101


// [literal-other] [platform-check] A union of literals with the open arm `Other Str` crosses as a
// plain string, unchecked since any string is admitted, and is classified by value on the Salvo
// side.
//--- an_open_literal_union_crosses_as_its_base
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;
use crate::unions::*;

pub fn region(n: i32) -> String {
    if n == 1 { "us".to_string() } else { "mars".to_string() }
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*
fun region(n: Int): String {
    return if (n == 1) "us" else "mars"
}
// FILE: main.sv
type Region = "us" | "eu" | Other Str

platform fn region(n: Int) [] -> Region

fn show(r: Region) -> Str {
    return when r {
        is "us" { "US" }
        is "eu" { "EU" }
        is Other { "other ${r}" }
    }
}

fn main() [use] {
    use StdConsole()
    println("${show(region(1))} ${show(region(2))}")
}
//= stdout
//= US other mars

// [literal-other] [platform-factory] Beside a tagged `Valid Str` the open arm shares the
// literals' runtime arm (factory `str`) and `Valid` has its own (factory `valid`). Kotlin only:
// on Rust a named union's factories in a host position are named like the type
// (`platform-factory`'s clash, ROADMAP).
//--- an_open_arm_beside_a_tagged_arm_crosses_by_its_factory
// BACKENDS: kotlin
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*
fun wider(n: Int): salvo.Union2<String, String> {
    @Suppress("UNCHECKED_CAST")
    return (when (n) { 1 -> Wider.str("a"); 2 -> Wider.str("zz"); else -> Wider.valid("v") }) as salvo.Union2<String, String>
}
// FILE: main.sv
type Wider = "a" | Other Str | Valid Str

platform fn wider(n: Int) [] -> Wider

fn wide(w: Wider) -> Str {
    return when w {
        is "a" { "A" }
        is Other { "other ${w}" }
        is Valid { "valid ${w}" }
    }
}

fn main() [use] {
    use StdConsole()
    println("${wide(wider(1))} ${wide(wider(2))} ${wide(wider(3))}")
}
//= stdout
//= A other zz valid v
