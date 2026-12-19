// [fn-dotted-head] [ns-claim] A function about a qualifier is a top-level
// dotted head, `fn Positive.half`: called through the namespace lookup, by a
// dot call, and as the qualifier's body fns are, since it is in the
// qualifier's namespace.

//--- called by its full name and by a dot call
qualifier Positive for Int {
    fn qualifies(n: Int) -> Bool {
        return n > 0
    }
}

fn Positive.half(n: Positive Int) [] -> Int {
    return n / 2
}

fn full_name(n: Int) [] -> Int {
    if n is Positive {
        return Positive.half(n)
    }
    return 0
}

fn dot_call(n: Int) [] -> Int {
    if n is Positive {
        return n.half()
    }
    return 0
}

fn bare(n: Int) [] -> Int {
    if n is Positive {
        return half(n)
    }
    return 0
}

//--- beside a block of the qualifier's name it is one flat name
qualifier Positive for Int {
    fn qualifies(n: Int) -> Bool {
        return n > 0
    }
}

namespace Positive {
    fn half(n: Positive Int) -> Int {
        return n / 2
    }
}

//~ error[fn-overload-return:duplicate-fn]
fn Positive.half(n: Positive Int) [] -> Int {
    return n / 2
}
