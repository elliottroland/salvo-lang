// [handler-member-ns] A handler's method written in the namespace of one of
// its effects, beside a flat method.
effect A {
    fn close(s: Int) -> Int
    fn open(path: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

handler Both(base: Int) for A, B {
    state {
        opened: Int = 0
    }

    fn A.close(s: Int) -> Int {
        return s + base
    }

    fn B.close(s: Int) -> Str {
        return "closed"
    }

    fn open(path: Int) -> Int {
        opened = opened + 1
        return path
    }
}
