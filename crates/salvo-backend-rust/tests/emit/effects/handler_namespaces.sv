// [rs-handler-faces] A method in an effect's namespace is the trait method of
// that effect's impl alone.

//--- each_face_impl_takes_its_own_method
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

handler Both() for A, B {
    fn A.close(s: Int) -> Int {
        return s + 1
    }
    fn B.close(s: Int) -> Str {
        return "b"
    }
}

fn main() [use] -> None {
    use Both()
}
//~ emits: impl crate::__Stateless_A_ for Both {
//~ emits: impl crate::__Stateless_B_ for Both {
//~ emits: fn close(&self, s: i32) -> String {
