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

//--- a_function_of_the_name_that_cannot_take_the_arguments_leaves_the_member_the_call
effect Walk {
    fn next(it: Mut MyIter) -> Int => it
    fn twice(it: Mut MyIter) -> Int => it
}

struct MyIter canbe Mut { at: Int }

fn width(s: Str) -> Int { return 0 }

handler Walking for Walk {
    fn next(it: Mut MyIter) -> Int { return it.at }
    fn twice(it: Mut MyIter) -> Int { return next(it) + next(it) }
}

//--- a_function_of_the_name_that_takes_the_arguments_makes_a_bare_call_ambiguous
effect Calc {
    fn label(n: Int) -> Str
    fn twice(n: Int) -> Str
}

fn label(n: Int) -> Str { return "free${n}" }

handler Plain for Calc {
    fn label(n: Int) -> Str { return "own${n}" }
    fn twice(n: Int) -> Str {
        //~ error[handler-own-call:ambiguous]
        return label(n)
    }
}

//--- a_function_of_the_name_makes_a_bare_call_ambiguous
effect Calc {
    fn width(n: Int) -> Int
    fn twice(n: Int) -> Int
}

fn width(n: Int) -> Str { return "free${n}" }

handler Plain for Calc {
    fn width(n: Int) -> Int { return n }
    fn twice(n: Int) -> Int {
        //~ error[handler-own-call:ambiguous]
        let own: Int = width(n)
        return own + own
    }
}

//--- self_dot_names_the_member_and_a_module_path_the_function
effect Calc {
    fn width(n: Int) -> Int
    fn twice(n: Int) -> Int
    fn label(n: Int) -> Str
}

fn width(n: Int) -> Str { return "free${n}" }

handler Plain for Calc {
    fn width(n: Int) -> Int { return n }
    fn twice(n: Int) -> Int { return self.width(n) + self.width(n) }
    fn label(n: Int) -> Str { return main/width(n) }
}

//--- self_dot_reaches_a_plain_member_and_checks_its_arguments
effect Calc {
    fn double(n: Int) -> Int
    fn quad(n: Int) -> Int
}

handler Plain for Calc {
    fn double(n: Int) -> Int { return n + n }
    fn quad(n: Int) -> Int {
        //~ error[call-resolve:no-overload]
        return self.double("two")
    }
}

//--- self_dot_of_a_name_with_no_member_is_refused
effect Calc {
    fn quad(n: Int) -> Int
}

fn helper(n: Int) -> Int { return n }

handler Plain for Calc {
    fn quad(n: Int) -> Int {
        //~ error[actor-self-send:no-member]
        return self.helper(n)
    }
}

//--- a_bare_call_of_an_own_send_fn_is_a_self_send
actor effect Steps {
    send fn start(n: Int)
    send fn later(n: Int)
}

handler Stepping() for Ordered Steps {
    mailbox { capacity: 4 }
    state { sum: Int = 0 }
    send fn start(n: Int) {
        later(n)
        later(n + 1)
    }
    send fn later(n: Int) { sum = sum + n }
}

//--- a_function_of_the_name_makes_a_bare_own_send_ambiguous
actor effect Steps {
    send fn start(n: Int)
    send fn later(n: Int)
}

fn later(n: Int) -> Int { return n }

handler Stepping() for Ordered Steps {
    mailbox { capacity: 4 }
    state { sum: Int = 0 }
    send fn start(n: Int) {
        //~ error[handler-own-call:ambiguous]
        later(n)
    }
    send fn later(n: Int) { sum = sum + n }
}

//--- both_remedies_of_the_own_send_ambiguity
actor effect Steps {
    send fn start(n: Int)
    send fn later(n: Int)
}

fn later(n: Int) -> Int { return n }

handler Stepping() for Ordered Steps {
    mailbox { capacity: 4 }
    state { sum: Int = 0 }
    send fn start(n: Int) {
        self.later(n)
        sum = sum + main/later(n)
    }
    send fn later(n: Int) { sum = sum + n }
}

//--- a_lambda_cannot_call_an_own_send_fn
actor effect Steps {
    send fn start(n: Int)
    send fn later(n: Int)
}

handler Stepping() for Ordered Steps {
    mailbox { capacity: 4 }
    state { sum: Int = 0 }
    send fn start(n: Int) {
        //~ error[handler-own-call:in-lambda]
        let f = (x: Int) -> None { later(x) }
        f(n)
    }
    send fn later(n: Int) { sum = sum + n }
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

//--- a_function_of_the_name_makes_a_mixed_handlers_bare_send_ambiguous
effect Random {
    fn next() -> Int
    fn pair() -> Int
}

fn advance(out: Reply<Int>) -> Int { return 0 }

handler Cyclic for Random {
    mailbox { capacity: 8 }
    state { cursor: Int = 0 }
    send fn advance(out: Reply<Int>) => !out { send(out, cursor) }
    fn next() -> Int {
        //~ error[handler-own-call:ambiguous]
        return waitfor got: Reply<Int> { advance(got) }
    }
    fn pair() -> Int { return 2 }
}

//--- a_plain_member_of_a_mixed_handler_is_not_called_from_a_send_member
effect Random {
    fn next() -> Int
}

handler Cyclic for Random {
    mailbox { capacity: 8 }
    send fn advance(out: Reply<Int>) => !out {
        //~ error[actor-self-send:servant-plain]
        send(out, self.next())
    }
    fn next() -> Int { return 1 }
}

//--- a_local_of_the_name_comes_before_an_own_send_fn
actor effect Steps {
    send fn start(n: Int)
    send fn later(n: Int)
}

handler Stepping() for Ordered Steps {
    mailbox { capacity: 4 }
    state { sum: Int = 0 }
    send fn start(n: Int) {
        let later = (x: Int) -> Int { return x + 1 }
        sum = later(n)
    }
    send fn later(n: Int) { sum = sum + n }
}

//--- self_dot_never_falls_through_to_a_function_of_the_name
effect Calc {
    fn width(n: Int) -> Int
    fn twice(n: Int) -> Int
}

fn width(s: Str) -> Int { return 0 }

handler Plain for Calc {
    fn width(n: Int) -> Int { return n }
    fn twice(n: Int) -> Int {
        //~ error[call-resolve:no-overload]
        return self.width("two")
    }
}

//--- an_own_send_fn_comes_before_a_dependency_member_of_the_name
actor effect Steps {
    send fn start(n: Int)
    send fn later(n: Int)
}

effect Later {
    fn later(n: Int) -> Int
}

handler Stepping() [Later] for Ordered Steps {
    mailbox { capacity: 4 }
    state { sum: Int = 0 }
    send fn start(n: Int) { later(n) }
    send fn later(n: Int) { sum = sum + n }
}
