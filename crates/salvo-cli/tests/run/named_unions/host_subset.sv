// [union-wire] [platform-check] What the host hands back at a subset's type is checked against the
// subset, by arm name, as a decoder checks it: a platform fn's result, an effect member's result
// and the answer a host sends on a `Reply`. A value outside the subset fails where it crosses.

//--- a_host_result_inside_its_subset_passes
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn pick(n: i32) -> crate::Event {
    if n == 1 { crate::Event::Ping(Ping { n: 1 }) } else { crate::Event::Pong(Pong { n: 2 }) }
}

pub fn picks(n: i32) -> Vec<crate::Event> {
    vec![crate::Event::Ping(Ping { n }), crate::Event::Pong(Pong { n })]
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*

fun pick(n: Int): Event = if (n == 1) Event.Ping(Ping(1)) else Event.Pong(Pong(2))

fun picks(n: Int): List<Event> = listOf(Event.Ping(Ping(n)), Event.Pong(Pong(n)))
// FILE: main.sv
struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

platform fn pick(n: Int) [] -> Ping | Pong => n
platform fn picks(n: Int) [] -> List<Ping | Pong> => n

fn show(e: Ping | Pong) -> Str => e {
    return when e {
        is Ping e_ping { "ping ${e_ping.n}" }
        is Pong e_pong { "pong ${e_pong.n}" }
    }
}

fn main() [use] {
    use StdConsole()
    println(show(pick(1)))
    println(show(pick(2)))
    for e in picks(7) {
        println(show(e))
    }
}
//= stdout
//= ping 1
//= pong 2
//= ping 7
//= pong 7

//--- a_host_result_outside_its_subset_traps
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn pick(n: i32) -> crate::Event {
    crate::Event::Done(Done { n })
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*

fun pick(n: Int): Event = Event.Done(Done(n))
// FILE: main.sv
struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

platform fn pick(n: Int) [] -> Ping | Pong => n

fn main() [use] {
    use StdConsole()
    let e = pick(3)
    println("unreachable")
}
//= trap `platform fn pick`'s result was outside its subset [platform-check]

//--- a_host_list_with_an_arm_outside_the_subset_traps
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub fn picks(n: i32) -> Vec<crate::Event> {
    vec![crate::Event::Ping(Ping { n }), crate::Event::Done(Done { n })]
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*

fun picks(n: Int): List<Event> = listOf(Event.Ping(Ping(n)), Event.Done(Done(n)))
// FILE: main.sv
struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

platform fn picks(n: Int) [] -> List<Ping | Pong> => n

fn main() [use] {
    use StdConsole()
    println("${picks(1).size()}")
}
//= trap `platform fn picks`'s result was outside its subset [platform-check]

//--- a_host_effect_result_and_reply_are_checked
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub struct HostSource {
}

impl HostSource {
    pub fn new() -> Self {
        Self { }
    }
}

impl crate::SourcePlatformSync for HostSource {
    fn next(&self, n: i32) -> crate::Event {
        if n < 5 { crate::Event::Ping(Ping { n }) } else { crate::Event::Done(Done { n }) }
    }
    fn later(&self, n: i32, done: crate::scheduler::SalvoReply) {
        let done = done.hosted();
        std::thread::spawn(move || {
            done.send(if n < 5 { crate::Event::Pong(Pong { n }) } else { crate::Event::Done(Done { n }) })
        });
    }
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*

class HostSource : SourcePlatform {
    override fun next(n: Int): Event = if (n < 5) Event.Ping(Ping(n)) else Event.Done(Done(n))
    override fun later(n: Int, done: salvo.SalvoReply) {
        val host = done.hosted()
        Thread {
            try { host.send(if (n < 5) Event.Pong(Pong(n)) else Event.Done(Done(n))) } catch (e: IllegalStateException) { System.err.println(e.message); System.exit(3) }
        }.start()
    }
}
// FILE: main.sv
struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

effect Source {
    fn next(n: Int) [] -> Ping | Pong => n
    fn later(n: Int, done: Reply<Ping | Pong>) [] -> None => !n, !done
}

threadsafe platform handler HostSource() for Source

fn show(e: Ping | Pong) -> Str => e {
    return when e {
        is Ping e_ping { "ping ${e_ping.n}" }
        is Pong e_pong { "pong ${e_pong.n}" }
    }
}

fn main() [use] {
    use StdConsole()
    use HostSource()
    println(show(next(1)))
    let p = waitfor done: Reply<Ping | Pong> { later(2, done) }
    println(show(p))
    println(show(next(9)))
}
//= trap `Source.next`'s result was outside its subset [platform-check]
//= stdout
//= ping 1
//= pong 2

//--- a_host_reply_outside_its_subset_traps
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

pub struct HostSource {
}

impl HostSource {
    pub fn new() -> Self {
        Self { }
    }
}

impl crate::SourcePlatformSync for HostSource {
    fn next(&self, n: i32) -> crate::Event {
        if n < 5 { crate::Event::Ping(Ping { n }) } else { crate::Event::Done(Done { n }) }
    }
    fn later(&self, n: i32, done: crate::scheduler::SalvoReply) {
        let done = done.hosted();
        std::thread::spawn(move || {
            done.send(if n < 5 { crate::Event::Pong(Pong { n }) } else { crate::Event::Done(Done { n }) })
        });
    }
}
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*

class HostSource : SourcePlatform {
    override fun next(n: Int): Event = if (n < 5) Event.Ping(Ping(n)) else Event.Done(Done(n))
    override fun later(n: Int, done: salvo.SalvoReply) {
        val host = done.hosted()
        Thread {
            try { host.send(if (n < 5) Event.Pong(Pong(n)) else Event.Done(Done(n))) } catch (e: IllegalStateException) { System.err.println(e.message); System.exit(3) }
        }.start()
    }
}
// FILE: main.sv
struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

effect Source {
    fn next(n: Int) [] -> Ping | Pong => n
    fn later(n: Int, done: Reply<Ping | Pong>) [] -> None => !n, !done
}

threadsafe platform handler HostSource() for Source

fn show(e: Ping | Pong) -> Str => e {
    return when e {
        is Ping e_ping { "ping ${e_ping.n}" }
        is Pong e_pong { "pong ${e_pong.n}" }
    }
}

fn main() [use] {
    use StdConsole()
    use HostSource()
    println(show(next(1)))
    let p = waitfor done: Reply<Ping | Pong> { later(9, done) }
    println(show(p))
}
//= trap what the host sent on `Source.later` was outside its subset [platform-check]
//= stdout
//= ping 1
