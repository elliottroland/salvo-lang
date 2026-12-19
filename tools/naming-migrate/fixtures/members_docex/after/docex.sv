// A module whose doc comment shows a type with a body member:
//
// ```
// struct Version : Eq<self> by auto {
//     major: Int,
//     minor: Int
// }
//
// fn Version.cmp(a: Version, b: Version) -> Int by auto/cmp
// ```

fn main() {
}
