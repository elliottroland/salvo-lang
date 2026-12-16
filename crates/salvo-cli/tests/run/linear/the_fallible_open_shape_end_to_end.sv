// [linear-union-arm] the fallible-open shape, end to end
//
// Compile-and-run data ([test-run-data]), moved from the codegen tests.

//--- a_linear_union_arm

linear struct InputStream {
    path: Str
}

fn close(s: InputStream) [Console] -> None => !s {
    println("closed ${s.path}")
}

fn open(path: Str) -> Result<InputStream, Str>
=> !path {
    if size(path) > 0 {
        return Ok(InputStream {path: path})
    }
    return Err("empty path")
}

fn attempt(path: Str) [Console] -> None
=> !path {
    let r = open(path)
    when r {
        is Ok r_ok {
            println("opened")
            close(r_ok)
        }
        is Err r_err {
            println("error: ${r_err}")
        }
    }
}

fn main() [use] {
    use StdConsole()
    attempt("a.txt")
    attempt("")
}
//= stdout
//= opened
//= closed a.txt
//= error: empty path
