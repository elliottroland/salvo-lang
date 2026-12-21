// A filesystem confined to one directory: [RestrictedFs] wraps the
// filesystem already bound and lets the code under it reach only the files
// under a root directory.
//
// Bind it inside the scope it should confine. It **intercepts** `Fs`: it
// passes every operation on to whichever filesystem was bound before it,
// so the same handler confines the machine's files in production and a
// `MemFs` in a test. The code under it was not written to be confined and
// does not need to be.
//
// ```
// import std/fs/
// import std/fs/path/
// import std/fs/mem/
// import std/fs/restricted/
//
// fn main() [use] -> None {
//     use StdConsole()
//     use MemFs()
//     if true {
//         use RestrictedFs(path("sandbox"))
//         let wrote = write_str(path("notes/a.txt"), "hi")    // writes sandbox/notes/a.txt
//         if wrote is Err wrote_err {
//             ignore(wrote_err)
//         }
//         let secret = read_to_str(path("../secret.txt"))
//         when secret {
//             is Ok { println("read outside the sandbox") }
//             is Err secret_err { println("${detach(secret_err)}") }      // path escapes the root: ../secret.txt
//         }
//     }
//     println("${exists(path("sandbox/notes/a.txt"))}")   // true
// }
// ```
//
// **Paths are rebased.** Every path the code under it uses is taken
// relative to the root: `notes/a.txt` becomes `<root>/notes/a.txt`, and the
// code never learns where it is really running. Write relative paths in
// code meant to run confined.
//
// **Escapes are refused, and say so.** A path that would leave the root is
// answered as `Err PathEscapes`, not as `NotFound`. That covers an absolute
// path (it names a place of its own, which is not this handler's to grant)
// and a relative one whose `..` segments climb above the root:
// `sub/../probe.txt` stays inside, `../secret.txt` does not. `exists` has
// no error to answer, so for an escaping path it answers `false`.
//
// **Not a security boundary.** The check is on the text of the path alone.
// A symbolic link inside the root that points outside it is followed by the
// host, so the confinement keeps honest code to its directory but does not
// stand up to code trying to get out. Only the opens are checked; reading
// and writing a stream that was opened is the `Streams` handler's, as
// usual.

// Closing the symlink hole needs the host (`openat2(RESOLVE_BENEATH)`,
// `O_RESOLVE_BENEATH`, cap-std), which under this layering belongs to
// `RawFs`: recorded as the hardening path rather than pretended away here.

import std/fs/
import std/fs/path/
import std/stream/

// The path a restricted handler actually uses, or `None` when the request
// resolves outside its root. Absolute paths are refused outright: they say
// where they want to be, and that is not this handler's to grant.
//
// Resolution is right to left, counting the `..` segments still owed, which
// is how `a/../b` stays inside while `../b` does not — and needs no stack.
fn fs_resolve(root: Str, path: Str) [] -> Str? => root, path {
    if starts_with(path, "/") {
        return None
    }
    let segs = split(path, "/")
    let kept: Mut List<Str> = Mut List()
    let skip = 0
    let i = size(segs) - 1
    while i >= 0 {
        let seg = get(segs, i) ?: unreachable!()
        if seg == ".." {
            skip = skip + 1
        } else {
            if size(seg) == 0 || seg == "." {
                // An empty or `.` segment says nothing.
            } else {
                if skip > 0 {
                    skip = skip - 1
                } else {
                    kept.add(copy(seg))
                }
            }
        }
        i = i - 1
    }
    // Still owing a `..` at the top means the path climbed out of the root.
    if skip > 0 {
        return None
    }
    let parts: Mut List<Str> = Mut List()
    let j = size(kept) - 1
    while j >= 0 {
        parts.add(copy(get(kept, j) ?: unreachable!()))
        j = j - 1
    }
    let rel = join(parts, "/")
    if size(rel) == 0 {
        return copy(root)
    }
    return "${root}/${rel}"
}

// The refusal, as its own function because every member needs it.
fn fs_escaped(path: Str) [] -> Checked<FsError> => path {
    return checked<FsError>(PathEscapes { path: copy(path) })
}

// Confines the filesystem bound before it to the directory [root]: every
// path is taken relative to [root], and one that would leave it is refused
// as `Err PathEscapes`.
//
// [root] itself is a path in the filesystem being wrapped, relative to its
// working directory or absolute. Binding the handler consumes it, so pass a
// `copy` when the path is needed again afterwards. The module documentation
// above describes the rules and their limits.
//
// ```
// import std/fs/
// import std/fs/path/
// import std/fs/mem/
// import std/fs/restricted/
//
// fn confined(root: Path) [use] -> None => !root {
//     use MemFs()
//     use RestrictedFs(root)
//     let gone = delete(path("/etc/hosts"))                  // refused: absolute
//     if gone is Err gone_err {
//         ignore(gone_err)
//     }
// }
// ```
export handler RestrictedFs(root: Path) [inner: Fs] for Fs {
    fn open_read(path: Path) -> Result<InStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some = real
        return inner.open_read(Path { value: real_some })
    }

    fn open_read_at(path: Path, offset: Long) -> Result<InStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some2 = real
        return inner.open_read_at(Path { value: real_some2 }, offset)
    }

    fn open_write(path: Path) -> Result<OutStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some3 = real
        return inner.open_write(Path { value: real_some3 })
    }

    fn open_append(path: Path) -> Result<OutStream, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some4 = real
        return inner.open_append(Path { value: real_some4 })
    }

    // A refused path simply does not exist, since the answer is a `Bool` with
    // nowhere to put a reason.
    fn exists(path: Path) -> Bool => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return false
        }
        let Some real_some5 = real
        return inner.exists(Path { value: real_some5 })
    }

    fn metadata(path: Path) -> Result<FileInfo, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some6 = real
        return inner.metadata(Path { value: real_some6 })
    }

    fn list_dir(path: Path) -> Result<List<Str>, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some7 = real
        return inner.list_dir(Path { value: real_some7 })
    }

    fn create_dirs(path: Path) -> Result<None, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some8 = real
        return inner.create_dirs(Path { value: real_some8 })
    }

    fn delete(path: Path) -> Result<None, Checked<FsError>> => path {
        let path_text = to_str(path)
        let real = fs_resolve(to_str(root), path_text)
        if real is None {
            return Err(fs_escaped(path_text))
        }
        let Some real_some9 = real
        return inner.delete(Path { value: real_some9 })
    }

    // Both ends are checked: a rename is two paths, and either may escape.
    fn rename_path(from: Path, to: Path) -> Result<None, Checked<FsError>> => from, to {
        let from_text = to_str(from)
        let to_text = to_str(to)
        let real_from = fs_resolve(to_str(root), from_text)
        if real_from is None {
            return Err(fs_escaped(from_text))
        }
        let real_to = fs_resolve(to_str(root), to_text)
        if real_to is None {
            return Err(fs_escaped(to_text))
        }
        let Some real_from_some = real_from
        let Some real_to_some = real_to
        return inner.rename_path(Path { value: real_from_some }, Path { value: real_to_some })
    }
}
