// [handler-own-call] A bare call inside a handler member reaches the handler's own member of that
// name first, run inline in the current activation, on both backends.
//
// Compile-and-run data ([test-run-data]).

//--- a_member_calls_its_siblings_on_the_same_state
effect Calc {
    fn double(n: Int) -> Int
    fn quad(n: Int) -> Int
    fn calls() -> Int
}

handler Counting for Calc {
    state {
        count: Int = 0
    }
    fn double(n: Int) -> Int {
        count = count + 1
        return n + n
    }
    fn quad(n: Int) -> Int {
        return double(double(n))
    }
    fn calls() -> Int { return count }
}

fn main() [use] {
    use StdConsole()
    use Counting()
    println("${quad(3)} after ${calls()} calls")
}
//= stdout
//= 12 after 2 calls

//--- a_member_calls_a_member_of_another_face
effect Names {
    fn name(n: Int) -> Str
}

effect Greetings {
    fn hello(n: Int) -> Str
}

handler Both for Names, Greetings {
    fn name(n: Int) -> Str { return "n${n}" }
    fn hello(n: Int) -> Str { return "hello ${name(n)}" }
}

fn main() [use] {
    use StdConsole()
    use Both()
    println(hello(4))
    println(name(5))
}
//= stdout
//= hello n4
//= n5

//--- self_dot_names_the_member_beside_a_function_of_the_name
effect Sizes {
    fn size(n: Int) -> Int
    fn twice(n: Int) -> Int
}

fn size(n: Int) -> Int { return 100 + n }

handler Plain for Sizes {
    fn size(n: Int) -> Int { return n }
    fn twice(n: Int) -> Int { return self.size(n) + main/size(n) }
}

fn main() [use] {
    use StdConsole()
    use Plain()
    println(twice(1))
}
//= stdout
//= 102

//--- an_own_member_with_an_implicit
effect Show {
    fn show(n: Int, ?fmt: (Int) -> Str) -> Str
    fn both(n: Int) -> Str
}

fn stars(n: Int) -> Str { return "*${n}*" }

handler Showing for Show {
    fn show(n: Int, ?fmt: (Int) -> Str) -> Str { return fmt(n) }
    fn both(n: Int) -> Str {
        return "${show(n, fmt = stars)} ${show(n + 1, fmt = stars)}"
    }
}

fn main() [use] {
    use StdConsole()
    use Showing()
    println(both(1))
}
//= stdout
//= *1* *2*

//--- self_dot_calls_a_plain_member_inline
effect Calc {
    fn double(n: Int) -> Int
    fn quad(n: Int) -> Int
    fn calls() -> Int
}

handler Counting for Calc {
    state { count: Int = 0 }
    fn double(n: Int) -> Int {
        count = count + 1
        return n + n
    }
    fn quad(n: Int) -> Int { return self.double(self.double(n)) }
    fn calls() -> Int { return count }
}

fn main() [use] {
    use StdConsole()
    use Counting()
    println("${quad(3)} after ${calls()} calls")
}
//= stdout
//= 12 after 2 calls
