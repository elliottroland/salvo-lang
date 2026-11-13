// [expr-block] [comptime-value] A block expression, and a comptime head held
// as a value, print as the construct they are; a one-line block breaks as any
// body does, and stays on one line inside an interpolation.

fn values(n: Int) -> Int {
    let a = {
        n * 2
    }
    let b = {
        let c = a + 1
        c
    }
    {
        let t = 1
        print("${t} ${{ b }}")
    }
    return add({
        a
    }) + {}
}

comptime fn kinds<T is Struct>(v: T) -> Str => v {
    [for field in T.fields] {
        let k = [when field.type.kind] {
            is Struct {
                "s"
            }
            is Union {
                "u"
            }
            is Tuple {
                "t"
            }
            is FnType {
                refuse!("no fns")
            }
            is Opaque {
                "o"
            }
        }
        let sep = [if field.last] {
            ""
        } else {
            ", "
        }
        return "${k}${sep}"
    }
    return ""
}
