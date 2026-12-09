// unions
//
// Compile-and-run data ([test-run-data]), moved from the codegen tests.

//--- unions

type Precise = Good Str | BadText Str | BadFlag Bool

fn parse_age(input: Int) -> Result<Int, Str> {
    if input >= 0 {
        return Ok(input)
    }
    return Err("negative age")
}

fn describe(result: Result<Int, Str>) -> Str {
    let msg = when result {
        is Ok {
            "age ${result :: -Ok}"
        }
        is Err {
            "error: ${result :: -Err}"
        }
    }
    return msg
}

fn precise_of(b: Bool) -> Precise {
    if b { return Precise.Good "yes" }
    return Precise.BadFlag false
}

fn main() [use] -> None {
    use StdConsole
    let good = parse_age(36)
    println(describe(good))
    let bad = parse_age(-1)
    println(describe(bad))

    let precise = precise_of(true)
    if precise is BadText {
        println("err str: ${precise}")
    } elif precise is Good {
        println("ok: ${precise}")
    } else {
        println("err bool: ${precise}")
    }

    let value = when good {
        is Ok {
            good
        }
        is Err {
            return
        }
    }
    println("value plus one is ${value + 1}")
}
//= stdout
//= age 36
//= error: negative age
//= ok: yes
//= value plus one is 37
