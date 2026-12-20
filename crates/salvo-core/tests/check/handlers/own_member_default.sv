// [handler-own-call] A bare call inside a handler member reaches the handler's own member of
// that name first, run inline in the current activation; only a name the handler has no member
// for resolves as it does elsewhere (effects in scope, then functions).

//--- a_member_calls_its_sibling
effect Calc {
    fn double(n: Int) -> Int
    fn quad(n: Int) -> Int
}

handler Plain for Calc {
    fn double(n: Int) -> Int { return n + n }
    fn quad(n: Int) -> Int { return double(double(n)) }
}

fn run() [use] -> Int {
    use Plain()
    return quad(2)
}

//--- the_own_member_comes_before_a_function_of_the_name
effect Calc {
    fn size(n: Int) -> Int
    fn twice(n: Int) -> Int
}

fn size(n: Int) -> Str { return "free${n}" }

handler Plain for Calc {
    fn size(n: Int) -> Int { return n }
    fn twice(n: Int) -> Int {
        let own: Int = size(n)
        return own + own
    }
}

//--- a_name_the_handler_has_no_member_for_resolves_as_before
effect Calc {
    fn twice(n: Int) -> Int
}

fn helper(n: Int) -> Int { return n * 2 }

handler Plain for Calc {
    fn twice(n: Int) -> Int { return helper(n) }
}

//--- arguments_must_fit_the_own_member
effect Calc {
    fn double(n: Int) -> Int
    fn quad(n: Int) -> Int
}

handler Plain for Calc {
    fn double(n: Int) -> Int { return n + n }
    fn quad(n: Int) -> Int {
        //~ error[call-resolve:no-overload]
        return double("two")
    }
}

//--- a_local_of_the_name_comes_first
effect Calc {
    fn double(n: Int) -> Int
    fn quad(n: Int) -> Int
}

handler Plain for Calc {
    fn double(n: Int) -> Int { return n + n }
    fn quad(n: Int) -> Int {
        let twice = (x: Int) -> Int { return x * 2 }
        return twice(n) + double(n)
    }
}

//--- a_lambda_cannot_call_an_own_member
effect Calc {
    fn double(n: Int) -> Int
    fn quad(n: Int) -> Int
}

handler Plain for Calc {
    fn double(n: Int) -> Int { return n + n }
    fn quad(n: Int) -> Int {
        //~ error[handler-own-call:in-lambda]
        let f = (x: Int) -> Int { return double(x) }
        return f(n)
    }
}
