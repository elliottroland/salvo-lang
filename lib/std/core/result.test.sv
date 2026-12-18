fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 != 0 {
        return Err "odd: ${n}"
    }
    return Ok(n / 2)
}

fn port(s: Str) [] -> Result<Int, NonEmpty List<Str>> {
    let n = parse_int(s)
    if n is Some p {
        return Ok(p)
    }
    return Err(List("not a port: ${s}"))
}

fn name(s: Str) [] -> Result<Str, NonEmpty List<Str>> => !s {
    if size(s) == 0 {
        return Err(List("empty name"))
    }
    return Ok(s)
}

fn label(p: Int, n: Str) [] -> Str => p, !n {
    return "${n}:${p}"
}

test "a result takes the success or hands the failure on" {
    expect((half(8) ?: -1) == 4, "the success")
    expect((half(7) ?: -1) == -1, "the failure is the default")
    expect(half(7) is Err, "the failure arm")
    expect(half(8) is Ok, "the success arm")
}

test "results of the same arm and payload are equal" {
    expect(half(4) == half(4), "equal successes")
    expect(half(4) != half(6), "different successes")
    expect(half(3) == half(3), "equal failures")
    expect(half(3) != half(5), "different failures")
    expect(half(4) != half(3), "different arms")
}

test "both pairs two successes" {
    let r = both(port("80"), name("web"))
    expect(r is Ok, "both succeeded")
    let pair: Result<(Int, Str), NonEmpty List<Str>> = Ok((80, "web"))
    expect(r == pair, "the pair")
}

test "both collects the errors of both sides" {
    let r = both(port("x"), name(""))
    expect(r is Err, "both failed")
    let both_failed: Result<(Int, Str), NonEmpty List<Str>> = Err(List("not a port: x", "empty name"))
    expect(r == both_failed, "a's errors, then b's")
    let left = both(port("x"), name("web"))
    let one_failed: Result<(Int, Str), NonEmpty List<Str>> = Err(List("not a port: x"))
    expect(left == one_failed, "one side's errors")
}

test "map2 runs the function on two successes and collects errors otherwise" {
    let ok = map2(port("8080"), name("web"), (p: Int, n: Str) -> label(p, n))
    let combined: Result<Str, NonEmpty List<Str>> = Ok("web:8080")
    expect(ok == combined, "combined")
    let bad = map2(port("x"), name(""), (p: Int, n: Str) -> label(p, n))
    let both_failed: Result<Str, NonEmpty List<Str>> = Err(List("not a port: x", "empty name"))
    expect(bad == both_failed, "both sides' errors in order")
    let one = map2(port("80"), name(""), (p: Int, n: Str) -> label(p, n))
    let one_failed: Result<Str, NonEmpty List<Str>> = Err(List("empty name"))
    expect(one == one_failed, "one failure is a failure")
}

test "a link keeps the result and replaces the success" {
    let r = half(10)?.to_long()
    let five: Result<Long, Str> = Ok(5L)
    expect(r == five, "navigated")
    let e = half(9)?.to_long()
    expect(e is Err, "the failure passes through")
}
