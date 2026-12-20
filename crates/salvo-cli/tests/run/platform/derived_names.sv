// Names a backend derives from a Salvo name ([backend-derived-names]): what
// meets one is refused at emission (the backends' emit data), and what only
// looks like one compiles and runs.

// [backend-derived-names] [kt-derived-names] [rs-derived-names] Near misses:
// `CounterPlatform` and `MainKt` in another module than the effect and the
// file they would be derived from (a host interface and a facade class live
// in their own module's package), `CounterPlatformSync` beside an effect
// whose platform handler is not `threadsafe` (Rust derives that trait only
// for a threadsafe one), and a module `wires` beside the runtime's `wire`
// file.
//--- near_misses_of_derived_names_compile
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.rs
use crate::*;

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

import salvo.main.*

class HostCounter(start: Int) : CounterPlatform {
    private var at = start
    override fun next(step: Int): Int {
        at += step
        return at
    }
}
// FILE: shapes.sv
export struct CounterPlatform {
    n: Int
}

export struct MainKt {
    n: Int
}

export fn total(c: CounterPlatform, m: MainKt) -> Int {
    return c.n + m.n
}
// FILE: wires.sv
export fn wired() -> Str {
    return "wired"
}
// FILE: main.sv
import shapes/
import wires/

effect Counter {
    fn next(step: Int) -> Int => step
}

platform handler HostCounter(start: Int) for Counter

struct CounterPlatformSync {
    n: Int
}

fn main() [use] {
    use StdConsole()
    use HostCounter(10)
    println("${next(5)} ${next(1)}")
    let sync = CounterPlatformSync { n: 3 }
    println(total(CounterPlatform { n: 1 }, MainKt { n: 2 }) + sync.n)
    println(wired())
}
//= stdout
//= 15 16
//= 6
//= wired
