// An in-memory filesystem, [MemFs], for tests: the whole `Fs` surface, and
// the streams it opens, with no disk and no host underneath.
//
// Bind it where a program would bind the machine's filesystem, and the
// code under it reads and writes files as usual. One `use MemFs()` stands
// in for all four of the host's lines, because the handler provides both
// `Fs` and `Streams`: a file written through it has to land in its own map
// of files when the stream is closed. A test of other code that produces
// streams (a fake network client handing out bodies) binds `MemFs` too, and
// its streams are then `MemFs`'s.
//
// ```
// import std/fs/
// import std/fs/path/
// import std/fs/mem/
//
// fn main() [use] -> None {
//     use StdConsole()
//     use MemFs()
//     let wrote = write_str(path("logs/today.txt"), "started\n")
//     if wrote is Err wrote_err {
//         ignore(wrote_err)
//     }
//     println("${exists(path("logs"))}")                 // true: a file is in it
//     let names = list_dir(path("logs"))
//     when names {
//         is Ok names_ok { println("${names_ok}") }                  // [today.txt]
//         is Err names_err { ignore(names_err) }
//     }
// }
// ```
//
// **It starts empty.** A fresh `MemFs` holds no files; a test writes what
// it needs with the ordinary functions ([write_str], `open_write`) before
// running the code under test, and each `use MemFs()` is a filesystem of
// its own.
//
// **Directories are implicit.** A file's path is a key in a map, and a
// directory exists exactly while some file is under it. `create_dirs`
// therefore does nothing and succeeds; deleting a directory that still has
// files is an `IoError`, and once its last file is gone it no longer
// exists. `list_dir` answers the names sorted, and `rename_path` renames
// files only: a directory's path is `NotFound` to it.
//
// **Files are bytes**, as on a real disk, and every offset counts bytes, so
// code that confuses characters with bytes fails here the way it would in
// production. Text is decoded as strict UTF-8: a text read of bytes that
// are not valid UTF-8 fails (a line read stops there), and `close` reports
// the failure again, as the host does.
//
// **When writes appear.** A read sees the file as it was when the stream
// was opened. What a write stream writes appears in the file when the
// stream is flushed or closed, replacing what was there.
//
// A stream belongs to the provider that opened it: handing a `MemFs` stream
// to the host's `Streams`, or a host stream to `MemFs`, stops the program.
// Use all-host or all-memory, never a mix. `MemFs` starts no threads of its
// own, so an actor test may use it.
// @compilerrules [stream-provider]

import std/fs/
import std/fs/path/
import std/stream/

// What an open read stream is: what it reads — a snapshot of the file's bytes
// when it was opened, and a description for errors — how far the reader has
// consumed, and whether a strict decode has already failed on it (which ends
// iteration and surfaces at `close`).
struct MemRead {
    source: Str
    data: Bytes
    at: Int
    failed: Bool
}

// What an open write stream is: which file, and the bytes written so far.
// Closing (or flushing) publishes the buffer.
struct MemWrite {
    path: Str
    buffer: Bytes
}

// A filesystem in memory, providing `Fs` and `Streams` together: what a
// test binds, with `use MemFs()`, instead of the machine's filesystem. The
// module documentation above describes how it behaves.
//
// ```
// import std/fs/
// import std/fs/path/
// import std/fs/mem/
//
// fn roundtrip() [use] -> Bool {
//     use MemFs()
//     let wrote = write_str(path("a.txt"), "héllo")
//     if wrote is Err wrote_err {
//         ignore(wrote_err)
//         return false
//     }
//     let back = read_to_str(path("a.txt"))
//     when back {
//         is Ok back_ok { return back_ok == "héllo" }
//         is Err back_err {
//             ignore(back_err)
//             return false
//         }
//     }
// }
// ```
export handler MemFs for Fs, Streams {
    state {
        files: Mut Map<Str, Bytes> = Mut Map()
        reads: Mut Map<Long, MemRead> = Mut Map()
        writes: Mut Map<Long, MemWrite> = Mut Map()
    }

    fn open_read(path: Path) -> Result<InStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let content = get(files, path_text)
        if content is None {
            return Err(checked<FsError>(NotFound { path: copy(path_text) }))
        }
        let handle = fresh_handle()
        let Some content_some = content
        put(reads, copy(handle), MemRead { source: copy(path_text), data: copy(content_some), at: 0, failed: false })
        return Ok(InStream { handle: copy(handle) })
    }

    fn open_read_at(path: Path, offset: Long) -> Result<InStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let content = get(files, path_text)
        if content is None {
            return Err(checked<FsError>(NotFound { path: copy(path_text) }))
        }
        // A seek is a byte offset and nothing else — landing between the bytes
        // of a character is legal here exactly as it is on the host, and the
        // *decode* is what fails afterwards. Past the end reads as the end.
        let at = to_int(offset)
        if at < 0 {
            at = 0
        }
        let Some content_some2 = content
        let end = size(content_some2)
        if at > end {
            at = end
        }
        let handle = fresh_handle()
        put(reads, copy(handle), MemRead { source: copy(path_text), data: copy(content_some2), at: at, failed: false })
        return Ok(InStream { handle: copy(handle) })
    }

    fn open_write(path: Path) -> Result<OutStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let handle = fresh_handle()
        let empty = mut_bytes()
        put(writes, copy(handle), MemWrite { path: copy(path_text), buffer: empty })
        return Ok(OutStream { handle: copy(handle) })
    }

    fn open_append(path: Path) -> Result<OutStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let existing = get(files, path_text)
        let start = mut_bytes()
        if existing is None {
            // Nothing there yet: appending starts from empty.
        } elif existing is Some existing_some {
            start.append(existing_some)
        }
        let handle = fresh_handle()
        put(writes, copy(handle), MemWrite { path: copy(path_text), buffer: start })
        return Ok(OutStream { handle: copy(handle) })
    }

    fn exists(path: Path) -> Bool => path {
        let path_text = to_str(path)
        if contains_key(files, path_text) {
            return true
        }
        return fs_has_children(files, path_text)
    }

    fn metadata(path: Path) -> Result<FileInfo, Checked<FsError>> => path {
        let path_text = to_str(path)
        let content = get(files, path_text)
        if content is None {
            if fs_has_children(files, path_text) {
                return Ok(FileInfo { size: 0, is_dir: true })
            }
            return Err(checked<FsError>(NotFound { path: copy(path_text) }))
        }
        let Some content_some3 = content
        return Ok(FileInfo { size: to_long(size(content_some3)), is_dir: false })
    }

    fn list_dir(path: Path) -> Result<List<Str>, Checked<FsError>> => path {
        let path_text = to_str(path)
        if contains_key(files, path_text) {
            return Err(checked<FsError>(NotADirectory { path: copy(path_text) }))
        }
        if !fs_has_children(files, path_text) {
            return Err(checked<FsError>(NotFound { path: copy(path_text) }))
        }
        // A `Set` keeps insertion order and does the deduplication, so the
        // sorted list below is the same on both backends [col-insertion-order].
        let names: Mut Set<Str> = Mut Set()
        let prefix = "${path_text}/"
        for { key } in files {
            if starts_with(key, prefix) {
                let rest = trim_prefix(key, prefix)
                let cut = index_of(rest, "/")
                let name = rest
                if cut is Int cut_int {
                    let head = substr(rest, 0, cut_int)
                    if head is Str head_str {
                        name = copy(head_str)
                    }
                }
                names.add(copy(name))
            }
        }
        let sorted: List<Str> = sort(to_list(names))
        return Ok(sorted)
    }

    fn create_dirs(path: Path) -> Result<None, Checked<FsError>> => path {
        let path_text = to_str(path)
        // Directories are implicit here: there is nothing to create, and
        // reporting success is what the host does for an existing tree.
        return Ok(None)
    }

    fn delete(path: Path) -> Result<None, Checked<FsError>> => path {
        let path_text = to_str(path)
        if contains_key(files, path_text) {
            remove(files, path_text)
            return Ok(None)
        }
        if fs_has_children(files, path_text) {
            return Err(checked<FsError>(IoError { path: copy(path_text), message: "directory not empty" }))
        }
        return Err(checked<FsError>(NotFound { path: copy(path_text) }))
    }

    fn rename_path(from: Path, to: Path) -> Result<None, Checked<FsError>> => from, to {
        let from_text = to_str(from)
        let to_text = to_str(to)
        let content = get(files, from_text)
        if content is None {
            return Err(checked<FsError>(NotFound { path: copy(from_text) }))
        }
        let Some content_some4 = content
        let bytes: Bytes = copy(content_some4)
        remove(files, from_text)
        put(files, copy(to_text), bytes)
        return Ok(None)
    }

    // The reads delegate to module functions rather than to each other: a
    // handler member may not call a member of the effect it implements, and
    // the shared logic has to live somewhere both can reach.
    fn read_line(s: InStream) -> Str | None => s {
        return mem_read_line(reads, s.handle)
    }

    fn read_all(s: InStream) -> Result<Str, Checked<StreamError>> => s {
        return mem_read_all(reads, s.handle)
    }

    fn read_bytes(s: InStream, max: Int) -> Result<Bytes, Checked<StreamError>> => s {
        return mem_read_bytes(reads, s.handle, max)
    }

    // The fill-a-buffer reads: each is its returning sibling with
    // the destination handed in, so the fake has the same three shapes the
    // host does.
    // @compilerrules [fs-read-to]
    fn read_to_bytes(s: InStream, buf: Mut Bytes, max: Int) -> Result<Int, Checked<StreamError>> => s, buf: Mut {
        let got = mem_read_bytes(reads, s.handle, max)
        when got {
            is Err {
                return got
            }
            is Ok got_ok {
                let data: Bytes = got_ok
                buf.append(data)
                return Ok(size(data))
            }
        }
    }

    fn read_to_str(s: InStream, buf: Mut Str) -> Result<Long, Checked<StreamError>> => s, buf: Mut {
        let got = mem_read_all(reads, s.handle)
        when got {
            is Err {
                return got
            }
            is Ok got_ok2 {
                let text: Str = got_ok2
                buf.append(text)
                return Ok(byte_size(text))
            }
        }
    }

    fn read_line_to(s: InStream, buf: Mut Str) -> Bool => s, buf: Mut {
        let line = mem_read_line(reads, s.handle)
        when line {
            is Str line_str {
                buf.append(line_str)
                return true
            }
            is None {
                return false
            }
        }
    }

    fn in_position(s: InStream) -> Long => s {
        // The bytes consumed, and nothing to convert: the store *is* bytes.
        return to_long(mem_read_state(reads, s.handle).at)
    }
    fn in_close(s: InStream) -> Result<None, Checked<StreamError>> => !s {
        let open = mem_read_state(reads, s.handle)
        let failed = copy(open.failed)
        let source = copy(open.source)
        remove(reads, s.handle)
        if failed {
            // The recorded read failure, reported where the host reports it.
            return Err(checked<StreamError>(InvalidUtf8 { source: source }))
        }
        return Ok(None)
    }

    // In memory there is nothing to wait for, so the answer
    // is sent at once — still as a later activation, never inside this call.
    // A read of up to 64 KiB, as the host's is: the chunk size is the
    // provider's.
    // @compilerrules [stream-receive]
    fn receive(s: InStream, reply: Reply<Read<Packet, Checked<StreamError>>>) -> None => !s, !reply {
        let got = mem_read_bytes(reads, s.handle, 65536)
        when got {
            is Err got_err {
                let open = mem_read_state(reads, s.handle)
                remove(reads, s.handle)
                reply.send(
                    Err(checked<StreamError>(StreamFailed { source: copy(open.source), message: "read failed" }))
                )
                ignore(got_err)
                return None
            }
            is Ok got_ok3 {
                let data: Bytes = got_ok3
                if size(data) == 0 {
                    remove(reads, s.handle)
                    reply.send(End)
                    return None
                }
                reply.send(Ok(Packet { bytes: data, stream: s }))
            }
        }
    }

    // A stream over [data], in this table.
    // @compilerrules [stream-from-bytes]
    fn from_bytes(data: Bytes) -> InStream => !data {
        let handle = fresh_handle()
        put(reads, copy(handle), MemRead { source: "<bytes>", data: data, at: 0, failed: false })
        return InStream { handle: copy(handle) }
    }

    fn write(s: OutStream, text: Str) -> Long => s, text {
        return mem_append(writes, s.handle, to_bytes(text))
    }

    fn write_line(s: OutStream, text: Str) -> Long => s, text {
        return mem_append(writes, s.handle, to_bytes("${text}\n"))
    }

    fn write_bytes(s: OutStream, data: Bytes) -> Long => s, data {
        return mem_append(writes, s.handle, copy(data))
    }

    fn out_position(s: OutStream) -> Long => s {
        return to_long(size(mem_write_state(writes, s.handle).buffer))
    }

    fn flush(s: OutStream) -> Result<None, Checked<StreamError>> => s {
        let open = mem_write_state(writes, s.handle)
        put(files, copy(open.path), copy(open.buffer))
        return Ok(None)
    }

    fn out_close(s: OutStream) -> Result<None, Checked<StreamError>> => !s {
        let open = mem_write_state(writes, s.handle)
        put(files, copy(open.path), copy(open.buffer))
        remove(writes, s.handle)
        return Ok(None)
    }
}

// Whether anything in [files] lives *under* [path] — which is what makes a
// directory exist in a filesystem whose directories are implicit.
fn fs_has_children(files: Map<Str, Bytes>, path: Str) [] -> Bool => files, path {
    let prefix = "${path}/"
    for { key } in files {
        if starts_with(key, prefix) {
            return true
        }
    }
    return false
}

// The index of the first `\n` at or after [from], or the end of [data] when
// there is none — which is where an unterminated last line stops.
fn mem_find_newline(data: Bytes, from: Int) [] -> Int => data {
    let end = size(data)
    let i = from
    while i < end {
        if to_int(get(data, i) ?: unreachable!()) == 10 {
            return i
        }
        i = i + 1
    }
    return end
}

// Appends [data] to the open write stream [handle], answering how many bytes
// it took — the one place all three write members meet, since they differ
// only in what they turn into bytes.
fn mem_append(writes: Mut Map<Long, MemWrite>, handle: Long, data: Bytes) [] -> Long => writes: Mut, handle, data {
    let open = mem_write_state(writes, handle)
    let grown = mut_bytes(open.buffer)
    grown.append(data)
    let buffer: Bytes = grown
    put(writes, copy(handle), MemWrite { path: copy(open.path), buffer: buffer })
    return to_long(size(data))
}

// The state of an open stream, or a trap: a handle this
// table never minted is a stream from another provider — a host stream handed
// to `MemFs` — which is a program bug, not a condition to report.
// @compilerrules [stream-provider]
fn mem_read_state(reads: Map<Long, MemRead>, handle: Long) [] -> MemRead => reads, handle {
    let open = get(reads, handle)
    if open is None {
        unreachable!("stream handle ${handle} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]")
    }
    let Some open_some = open
    return MemRead { source: copy(open_some.source), data: copy(open_some.data), at: open_some.at, failed: open_some.failed }
}

fn mem_write_state(writes: Map<Long, MemWrite>, handle: Long) [] -> MemWrite => writes, handle {
    let open = get(writes, handle)
    if open is None {
        unreachable!("stream handle ${handle} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]")
    }
    let Some open_some2 = open
    return MemWrite { path: copy(open_some2.path), buffer: copy(open_some2.buffer) }
}

// The reads, as functions over the handler's own state — see the note on the
// members that call them.

// The next line at the stream's position, without its terminator; absent at
// the end of the stream or after a strict-decode failure (which is recorded,
// so `close` can report it).
fn mem_read_line(reads: Mut Map<Long, MemRead>, handle: Long) [] -> Str | None => reads: Mut, handle {
    let open = mem_read_state(reads, handle)
    if open.failed {
        return None
    }
    let at = open.at
    let bytes: Bytes = copy(open.data)
    let end = size(bytes)
    if at >= end {
        return None
    }
    // Up to and including the `\n`, which is consumed but not returned.
    let stop = mem_find_newline(bytes, at)
    let line = slice(bytes, at, stop) ?: unreachable!()
    let next_at = stop
    if stop < end {
        next_at = stop + 1
    }
    let text = str_of_bytes(line)
    if text is None {
        put(reads, copy(handle), MemRead { source: copy(open.source), data: bytes, at: next_at, failed: true })
        return None
    }
    put(reads, copy(handle), MemRead { source: copy(open.source), data: bytes, at: next_at, failed: false })
    // `\r\n` and `\n` both end a line, and neither is part of it.
    let Some text_some = text
    return trim_suffix(text_some, "\r")
}

// Everything left in the stream, decoded strictly.
fn mem_read_all(
    reads: Mut Map<Long, MemRead>,
    handle: Long
) [] -> Result<Str, Checked<StreamError>> => reads: Mut, handle {
    let open = mem_read_state(reads, handle)
    let source: Str = copy(open.source)
    if open.failed {
        return Err(checked<StreamError>(InvalidUtf8 { source: source }))
    }
    let bytes: Bytes = copy(open.data)
    let end = size(bytes)
    let rest = slice(bytes, open.at, end) ?: unreachable!()
    let text = str_of_bytes(rest)
    if text is None {
        put(reads, copy(handle), MemRead { source: copy(source), data: bytes, at: end, failed: true })
        return Err(checked<StreamError>(InvalidUtf8 { source: copy(source) }))
    }
    put(reads, copy(handle), MemRead { source: copy(source), data: bytes, at: end, failed: false })
    let Some t = text
    return Ok(t)
}

// Up to [max] bytes from the stream's position, undecoded.
fn mem_read_bytes(
    reads: Mut Map<Long, MemRead>,
    handle: Long,
    max: Int
) [] -> Result<Bytes, Checked<StreamError>> => reads: Mut, handle {
    let open = mem_read_state(reads, handle)
    let source: Str = copy(open.source)
    if open.failed {
        return Err(checked<StreamError>(InvalidUtf8 { source: source }))
    }
    let bytes: Bytes = copy(open.data)
    let stop = open.at + max
    if max < 0 {
        stop = open.at
    }
    let end = size(bytes)
    if stop > end {
        stop = end
    }
    let taken = slice(bytes, open.at, stop) ?: unreachable!()
    put(reads, copy(handle), MemRead { source: copy(source), data: bytes, at: stop, failed: false })
    return Ok(taken)
}
