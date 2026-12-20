// std's filesystem [platform-handler] [linear-group]: the host seam and the
// handlers layered over it.

//--- the_fs_surface_emits_a_host_seam_and_a_dependency_field
// [kt-platform-handler] [effect-handle] [kt-handle] What the layering
// emits: the effect interfaces, no class for the platform handler, and
// `DefaultFs` capturing its dependency as a **field typed by the effect's
// interface** — the JVM reference is the handle.
// std's `fs`, exercised end to end against real files — **verbatim the
// Rust backend's program** (`FS_PROGRAM` in codegen_tests.rs, whose
// `__DIR__` the run substitutes; nothing here runs it).
//~ emits(std/fs.kt): interface Fs {
// [effect-available] The stream operations are `stream`'s now, and the
// pass's discharger is a *fn* named `close` beside `Streams`' members.
//~ emits(std/stream.kt): interface Streams {
//~ emits(std/stream.kt): fun Lines_close(streams_: Streams, p: Lines)
// The host seam is its own module [mod-used-only]: a program that never
// opens a file links none of it. [effect-prereq] `DefaultFs` reaches the
// `Streams` in scope as a dependency it never wrote; the platform handler's
// class is the host's.
//~ emits(std/fs/host.kt): interface RawFs {
//~ emits(std/fs/host.kt): class DefaultFs(private val __dep0_: RawFs, private val __dep1_: salvo.std.stream.Streams) : salvo.std.fs.Fs
//~ !emits(std/fs/host.kt): class HostRawFs
// [stream-table] `HostRawStreams` is Salvo over the runtime's table.
//~ emits(std/stream/host.kt): interface RawStreams {
//~ emits(std/stream/host.kt): fun rawCloseRead(handle: Long)
//~ emits(std/stream/host.kt): class DefaultStreams(
//~ emits(std/stream/host.kt): class HostRawStreams
// std ships the host files, and they travel into the output (an empty
// `emits(path):` asks only that the file is emitted).
//~ emits(platform/std/fs/host.kt):
//~ emits(platform/std/runtime/streams.kt):
import std/fs/
import std/fs/path/
import std/fs/host/
import std/stream/
import std/stream/host/

fn FsError.describe(e: FsError) [] -> Str => e {
    if e is NotFound {
        return "not found"
    }
    if e is Streaming e_streaming {
        return describe(e_streaming.error)
    }
    return "other"
}

fn StreamError.describe(e: StreamError) [] -> Str => e {
    if e is InvalidUtf8 {
        return "not utf-8"
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    use HostRawStreams()
    use DefaultStreams()
    // The `use` site constructs the shipped host class through its package.
    //~ emits: = salvo.std.fs.host.__Platform_HostRawFs_()
    //~ emits: = salvo.std.fs.host.__Mon_RawFs_(__use_
    use HostRawFs()
    use DefaultFs()

    let dir = Path { value: "__DIR__" }
    let made = create_dirs(dir)
    when made {
        is Ok { println("made") }
        is Err made_err { println("made: ${describe(detach(made_err))}") }
    }

    let path = Path { value: "__DIR__/notes.txt" }
    let written = write_str(path, "alpha\nbeta\ngamma\n")
    when written {
        is Ok written_ok { println("wrote ${written_ok}") }
        is Err written_err { println("wrote: ${describe(detach(written_err))}") }
    }

    let all = read_lines(path)
    when all {
        is Ok all_ok { println("lines: ${all_ok}") }
        is Err all_err { println("lines: ${describe(detach(all_err))}") }
    }

    let opened = open_read(path)
    when opened {
        is Ok opened_ok {
            let p = lines(opened_ok)
            for line in p {
                println("line: ${line}")
            }
            let closed = close(p)
            when closed {
                is Ok { println("closed") }
                is Err closed_err { println("closed: ${describe(detach(closed_err))}") }
            }
        }
        is Err opened_err { println("open: ${describe(detach(opened_err))}") }
    }

    // A ranged open: "alpha\n" is six bytes, so the next line starts there.
    let tail = open_read_at(path, 6)
    when tail {
        is Ok tail_ok {
            let s: InStream = tail_ok
            let line = read_line(s)
            when line {
                is Str line_str { println("at 6: ${line_str}") }
                is None { println("at 6: end") }
            }
            println("position: ${in_position(s)}")
            let shut = in_close(s)
            when shut {
                is Ok { println("") }
                is Err shut_err { println("tail: ${describe(detach(shut_err))}") }
            }
        }
        is Err tail_err { println("tail: ${describe(detach(tail_err))}") }
    }

    let missing = read_to_str(Path { value: "__DIR__/nope.txt" })
    when missing {
        is Ok { println("unexpected") }
        is Err missing_err { println("missing: ${describe(detach(missing_err))}") }
    }

    let listed = list_dir(dir)
    when listed {
        is Ok listed_ok { println("dir: ${listed_ok}") }
        is Err listed_err { println("dir: ${describe(detach(listed_err))}") }
    }


    // [fs-bytes] The byte surface: a file that is not text, written and read
    // back exactly. `to_byte` keeps the low 8 bits and a `Byte` is unsigned on
    // both backends, so 255 prints as 255 on both — a signed byte would print
    // -1 on one of them [backend-parity].
    let out = open_write(Path { value: "__DIR__/raw.bin" })
    when out {
        is Ok out_ok {
            let w: OutStream = out_ok
            let data = bytes_of(to_byte(0), to_byte(255), to_byte(200))
            let n = write_bytes(w, data)
            let m = write(w, "hé")
            println("bytes: ${n} + ${m} at ${out_position(w)}")
            let shut = out_close(w)
            when shut {
                is Ok { println("wrote raw") }
                is Err shut_err2 { println("wrote raw: ${describe(detach(shut_err2))}") }
            }
        }
        is Err out_err { println("raw open: ${describe(detach(out_err))}") }
    }
    let raw = open_read(Path { value: "__DIR__/raw.bin" })
    when raw {
        is Ok raw_ok {
            let s: InStream = raw_ok
            let head = read_bytes(s, 3)
            when head {
                is Ok head_ok { println("read: ${head_ok} at ${in_position(s)} (${to_hex(head_ok)})") }
                is Err head_err { println("read: ${describe(detach(head_err))}") }
            }
            // Bytes and text off one stream: the position is bytes either way,
            // so the text read picks up exactly where the byte read stopped.
            let text = read_all(s)
            when text {
                is Ok text_ok { println("then: ${text_ok}") }
                is Err text_err { println("then: ${describe(detach(text_err))}") }
            }
            let shut = in_close(s)
            when shut {
                is Ok { println("read raw") }
                is Err shut_err3 { println("read raw: ${describe(detach(shut_err3))}") }
            }
        }
        is Err raw_err { println("raw read: ${describe(detach(raw_err))}") }
    }
    // Opening between the bytes of a character is a *seek*, not a decode: it
    // succeeds, and the strict decode afterwards is what fails — recorded, so
    // `close` reports it too [fs-errors-at-close].
    let split = open_read_at(Path { value: "__DIR__/raw.bin" }, 5)
    when split {
        is Ok split_ok {
            let s: InStream = split_ok
            let bad = read_all(s)
            when bad {
                is Ok bad_ok { println("split: ${bad_ok}") }
                is Err bad_err { println("split: ${describe(detach(bad_err))}") }
            }
            let shut = in_close(s)
            when shut {
                is Ok { println("split closed") }
                is Err shut_err4 { println("split close: ${describe(detach(shut_err4))}") }
            }
        }
        is Err split_err { println("split open: ${describe(detach(split_err))}") }
    }

    // [fs-read-to] The fill-a-buffer read: one buffer, cleared and refilled,
    // instead of a payload per step.
    let held = open_read(Path { value: "__DIR__/raw.bin" })
    when held {
        is Ok held_ok {
            let s: InStream = held_ok
            let buf = mut_bytes()
            let steps = 0
            let moved = 0
            let reading = true
            while reading {
                clear(buf)
                let got = read_to_bytes(s, buf, 2)
                if got is Err got_err {
                    println("read_to: ${describe(detach(got_err))}")
                    reading = false
                } elif got is Ok got_ok {
                    let n: Int = got_ok
                    if n == 0 {
                        reading = false
                    } else {
                        steps = steps + 1
                        moved = moved + n
                    }
                }
            }
            println("filled ${moved} bytes in ${steps} reads")
            let shut = in_close(s)
            when shut {
                is Ok { println("filled closed") }
                is Err shut_err5 { println("filled close: ${describe(detach(shut_err5))}") }
            }
        }
        is Err held_err { println("filled open: ${describe(detach(held_err))}") }
    }
    // The chunk pass: `for` over a stream's bytes, a fresh buffer per step.
    let ch = open_chunks(Path { value: "__DIR__/raw.bin" }, 4)
    when ch {
        is Ok ch_ok {
            let p = ch_ok
            let seen = 0
            for chunk in p {
                seen = seen + size(chunk)
            }
            println("pass saw ${seen} bytes")
            let shut = close(p)
            when shut {
                is Ok { println("pass closed") }
                is Err shut_err6 { println("pass close: ${describe(detach(shut_err6))}") }
            }
        }
        is Err ch_err { println("pass open: ${describe(detach(ch_err))}") }
    }
    // And the text side of `read_to`: a line per iteration, one builder.
    let lined = open_read(path)
    when lined {
        is Ok lined_ok {
            let s: InStream = lined_ok
            let line = Mut Str()
            let lines_seen = 0
            let reading = true
            while reading {
                clear(line)
                if read_line_to(s, line) {
                    lines_seen = lines_seen + 1
                } else {
                    reading = false
                }
            }
            println("read ${lines_seen} lines into one builder")
            let shut = in_close(s)
            when shut {
                is Ok { println("lines closed") }
                is Err shut_err7 { println("lines close: ${describe(detach(shut_err7))}") }
            }
        }
        is Err lined_err { println("lines open: ${describe(detach(lined_err))}") }
    }
    // The one-shots that own the buffer: a whole-file copy and a whole-file
    // byte read, with no stream and no buffer in sight.
    let copied = copy_file(path, Path { value: "__DIR__/copy.txt" })
    when copied {
        is Ok copied_ok { println("copied ${copied_ok}") }
        is Err copied_err { println("copied: ${describe(detach(copied_err))}") }
    }
    let all_bytes = read_to_bytes(Path { value: "__DIR__/copy.txt" })
    when all_bytes {
        is Ok all_bytes_ok { println("copy holds ${size(all_bytes_ok)} bytes") }
        is Err all_bytes_err { println("copy read: ${describe(detach(all_bytes_err))}") }
    }
    let gone_copy = delete(Path { value: "__DIR__/copy.txt" })
    when gone_copy {
        is Ok { println("copy deleted") }
        is Err gone_copy_err { println("copy deleted: ${describe(detach(gone_copy_err))}") }
    }
    let gone_bin = delete(Path { value: "__DIR__/raw.bin" })
    when gone_bin {
        is Ok { println("raw deleted") }
        is Err gone_bin_err { println("raw deleted: ${describe(detach(gone_bin_err))}") }
    }

    let gone = delete(path)
    when gone {
        is Ok { println("deleted") }
        is Err gone_err { println("deleted: ${describe(detach(gone_err))}") }
    }
    let gone_dir = delete(dir)
    when gone_dir {
        is Ok { println("removed") }
        is Err gone_dir_err { println("removed: ${describe(detach(gone_dir_err))}") }
    }
}
