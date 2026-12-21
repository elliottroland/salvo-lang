// [test-file] The tests of module `throw`: the report text of an error trace
// [error-trace-read], over traces built by hand, so the format is pinned by Salvo
// alone, the same on both backends.

fn element(kind: ErrorTraceElementKind, at: Str, function: Str) [] -> ErrorTraceElement => kind, at, function {
    return ErrorTraceElement { kind: copy(kind), at: copy(at), function: copy(function) }
}

fn trace_of(elements: List<ErrorTraceElement>, omitted: Int) [] -> ErrorTrace => elements, omitted {
    return ErrorTrace { elements: copy(elements), omitted, cause: None, causes_omitted: 0 }
}

// `count` elements `call  m:<i>:1  in m/f<i>`, numbered from `from`.
fn calls(from: Int, count: Int) [] -> Mut List<ErrorTraceElement> => from, count {
    let out = Mut List<ErrorTraceElement>()
    let i = from
    while i < from + count {
        add(out, element(Called, "m:${i}:1", "m/f${i}"))
        i = i + 1
    }
    return out
}

test "one line per element, innermost first, in three columns" {
    let t = trace_of(List(
        element(Thrown, "config:6:5", "config/read_port"),
        element(Called, "config:10:12", "config/load"),
        element(Caught, "config/test:2:16", "test \"loads a port\""),
    ), 0)
    expect_eq(t.to_str(), "thrown    config:6:5        in config/read_port\ncalled    config:10:12      in config/load\ncaught    config/test:2:16  in test \"loads a port\"")
}

test "each kind prints its word" {
    let t = trace_of(List(
        element(Thrown, "a:1:1", "a/f"),
        element(Called, "a:2:1", "a/g"),
        element(Rethrown, "a:3:1", "a/h"),
        element(Returned, "a:4:1", "a/i"),
        element(Caught, "a:5:1", "a/main"),
    ), 0)
    expect_eq(t.to_str(), "thrown    a:1:1  in a/f\ncalled    a:2:1  in a/g\nrethrown  a:3:1  in a/h\nreturned  a:4:1  in a/i\ncaught    a:5:1  in a/main")
}

test "a cause follows its trace, flush left, with its own column widths" {
    let cause = trace_of(List(element(Thrown, "lib/deep:120:9", "lib/deep/parse")), 0)
    let t = ErrorTrace {
        elements: List(element(Thrown, "app:3:5", "app/load"), element(Caught, "app:8:13", "app/main")),
        omitted: 0,
        cause: cause,
        causes_omitted: 0,
    }
    expect_eq(t.to_str(), "thrown    app:3:5   in app/load\ncaught    app:8:13  in app/main\ncaused by:\nthrown    lib/deep:120:9  in lib/deep/parse")
}

test "omitted elements show as one line after the innermost sixteen" {
    let kept = calls(1, 16)
    for e in calls(9956, 47) {
        add(kept, e)
    }
    let t = trace_of(kept, 9939)
    // The place column is as wide as the longest place, `m:10002:1`, plus two.
    let lines = t.to_str().split("\n")
    expect_eq(lines.size(), 64)
    expect_eq(lines.get(15) ?: "", "called    m:16:1     in m/f16")
    expect_eq(lines.get(16) ?: "", "... 9939 elements ...")
    expect_eq(lines.get(17) ?: "", "called    m:9956:1   in m/f9956")
}

test "one omitted element is singular" {
    let kept = calls(1, 16)
    for e in calls(18, 47) {
        add(kept, e)
    }
    let lines = trace_of(kept, 1).to_str().split("\n")
    expect_eq(lines.get(16) ?: "", "... 1 element ...")
}

test "omitted causes show as one line at the end" {
    let first = ErrorTrace { elements: List(element(Thrown, "a:1:1", "a/f")), omitted: 0, cause: None, causes_omitted: 0 }
    let two = ErrorTrace { elements: List(element(Thrown, "a:2:1", "a/g")), omitted: 0, cause: first, causes_omitted: 2 }
    expect_eq(two.to_str(), "thrown    a:2:1  in a/g\ncaused by:\nthrown    a:1:1  in a/f\n... 2 causes ...")
    let one = ErrorTrace { elements: List(element(Thrown, "a:2:1", "a/g")), omitted: 0, cause: None, causes_omitted: 1 }
    expect_eq(one.to_str(), "thrown    a:2:1  in a/g\n... 1 cause ...")
}

test "a runtime's flat parts become the nested trace" {
    let parts = List("$", "3", "#", "0", "thrown", "a:1:1", "a/f", "#", "5", "thrown", "a:2:1", "a/g", "returned", "a:3:1", "a/h", "caught", "a:4:1", "a/main")
    let t = error_trace_of_parts(parts) ?: unreachable!()
    expect_eq(t.causes_omitted, 3)
    expect_eq(t.omitted, 5)
    expect_eq(t.elements.size(), 3)
    let lines = t.to_str().split("\n")
    expect_eq(lines.get(1) ?: "", "returned  a:3:1  in a/h")
    let cause = t.cause ?: unreachable!()
    expect_eq(cause.elements.size(), 1)
    expect_eq(cause.causes_omitted, 0)
    expect(cause.cause is None, "the oldest cause has no cause")
    expect(error_trace_of_parts(None) is None, "no parts, no trace")
}
