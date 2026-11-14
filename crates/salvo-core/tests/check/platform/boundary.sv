// [platform-check] What crosses from host to Salvo.

// [platform-check] A constructive qualifier — no `qualifies`, so nothing can
// prove it of a host value — is trusted when the platform declaration sits in
// its module, as its constructors are (here), and refused from another
// (`other.sv`) (ABI D7).
qualifier Clean for Str

platform fn scrub(s: Str) [] -> Clean Str => s

// [platform-check] A check that walks a collection warns on the declaration
// (D10 C3); one that does not, does not.
//~ warning[platform-check:element-cost]
platform fn tiers() [] -> List<"a" | "b">
platform fn tier() [] -> "a" | "b"

// [platform-check] D10 C5: a platform fn's result may not borrow from its
// parameters — the host has no Salvo lifetimes to hand back.
struct Box { v: Str }

//~ error[platform-check:borrowed-return]
platform fn peek(b: Box) [] -> proj(b) Str => b

// [platform-check] D10 C2: the host builds a keyed container by its own
// identity, so a container keyed by a Salvo function is refused: a struct's
// stamped pair, and the floats' IEEE `cmp`, which no host ordering is. A
// key the host hashes itself crosses.
struct Pt : Hashed<self> by auto { x: Int }

platform fn plain_keys() [] -> Set<Str>
//~ error[platform-check:custom-key]
platform fn struct_keys() [] -> Set<Pt>
//~ error[platform-check:custom-key]
platform fn float_keys() [] -> SortedSet<Double>

// FILE: lib.sv
export qualifier Clean for Str

// FILE: other.sv
import lib.Clean

//~ error[platform-check:foreign-constructive]
platform fn scrub(s: Str) [] -> Clean Str => s
