// [stream-read] std.stream's `Read<T, ...E> = Ok T ?| End ?| Err ...E` on both backends: the
// numbers written to a file read back as `Ok`, the read past the end is the unit tag `End`, a
// pick keeps the data and passes the ending on, and a non-blocking `receive` ends with `End`.

//--- stream_read
import std/fs/
import std/fs/path/
import std/fs/mem/
import std/stream/

fn show(r: Read<Int, Checked<StreamError>>) [] -> Str => !r {
    return when r {
        is Ok r_ok { "ok ${r_ok}" }
        is End { "end" }
        is Err r_err { "err ${detach(r_err)}" }
    }
}

fn next_plus_one(s: InStream) [Streams] -> Read<Int, Checked<StreamError>> => s {
    let n = read_int(s) ?: return _
    return Ok(n + 1)
}

fn finish(r: Result<None, Checked<StreamError>>) [] -> None => !r {
    if r is Err r_err2 {
        ignore(r_err2)
    }
}

fn count(s: InStream, seen: Int) [Streams] -> Int => !s {
    let got = waitfor r: Reply<Read<Packet, Checked<StreamError>>> {
        receive(s, r)
    }
    when got {
        is Ok got_ok {
            let { bytes, stream } = got_ok
            return count(stream, seen + size(bytes))
        }
        is End {
            return seen
        }
        is Err got_err {
            ignore(got_err)
            return -1
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    use MemFs()
    let opened = open_write(path("/nums"))
    when opened {
        is Err opened_err {
        ignore(opened_err)
        return None
    }
        is Ok opened_ok {
    let out: OutStream = opened_ok
    let _a = write_int(out, 7)
    let _b = write_int(out, 41)
    finish(out_close(out))
    let reading = open_read(path("/nums"))
    when reading {
        is Err reading_err {
        ignore(reading_err)
        return None
    }
        is Ok reading_ok {
    let s: InStream = reading_ok
    println(show(read_int(s)))
    println(show(next_plus_one(s)))
    println(show(next_plus_one(s)))
    println(show(read_int(s)))
    finish(in_close(s))
    println("received ${count(from_bytes(to_bytes("hello")), 0)}")
        }
    }
        }
    }
}
//= stdout
//= ok 7
//= ok 42
//= end
//= end
//= received 5
