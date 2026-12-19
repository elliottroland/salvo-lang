// [kt-handler-faces] A handler with a method in an effect's namespace wears
// each effect as an object; the class itself implements none.

//--- a_split_handler_has_one_object_per_face
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

//~ emits: class Both {
handler Both() for A, B {
    //~ emits: val __face_A_main_: A = object : A {
    //~ emits: val __face_B_main_: B = object : B {
    fn A.close(s: Int) -> Int {
        return s
    }
    //~ emits: override fun close(s: Int): String {
    fn B.close(s: Int) -> Str {
        return "b"
    }
}

fn main() [use] -> None {
    use Both()
}

//--- a_handler_without_a_dotted_method_stays_a_subclass
effect A {
    fn ping(n: Int) -> Int
}

effect B {
    fn pong(n: Int) -> Int
}

//~ emits: class Plain : A, B {
handler Plain() for A, B {
    fn ping(n: Int) -> Int {
        return n
    }
    fn pong(n: Int) -> Int {
        return n
    }
}

fn main() [use] -> None {
    use Plain()
}

//--- a_generic_face_of_a_split_handler_is_refused
effect Box<T> {
    fn put(v: T) -> Int => v
}

effect Other {
    fn put(v: Int) -> Int
}

//~ refused[kt-handler-faces:generic-face]
handler Both() for Box<Int>, Other {
    fn Box.put(v: Int) -> Int => v {
        return 1
    }
    fn Other.put(v: Int) -> Int {
        return 2
    }
}

fn main() [use] -> None {
    use Both()
}
