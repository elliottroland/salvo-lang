// Amazon S3 from Salvo, with no AWS anywhere: objects in and out as streams,
// against the generated fake and an in-memory double, over an in-memory
// filesystem.
//
// `aws/s3` is generated from the service's Smithy model
// (`modules/aws/codegen`). An object's body is a `stream.InStream` — the same
// token a file is — so PutObject *from a file* hands over the stream
// `open_read` minted, and GetObject *to a file* `pipe`s the body it answers
// with into the stream `open_write` minted, without blocking a worker. Both
// ends live in the one `Streams` in scope: here `MemFs`, which wears `Fs` and
// `Streams` both; on the host, the table every host producer registers into.
//
// Nothing here imports `aws/s3/host`, so the build needs neither SDK.

import aws/
import aws/s3/
import std/fs/
import std/fs/mem/
import std/fs/path/
import std/stream/

// What a failure says, in a line.
fn describe(e: S3Failure) [] -> Str => e {
    when e {
        is AwsError e_awserror {
            return "${e_awserror.code}: ${e_awserror.message}"
        }
        is S3Error e_s3error {
            if e_s3error.code is "NoSuchKey" {
                return "no such key"
            }
            return "the service refused: ${e_s3error.code}"
        }
    }
}

// The size of the file at [path], or absent when it cannot be read — which
// `put_object` then refuses, since a streamed body must say its length.
fn size_of(path: Path) [Fs] -> Long? => path {
    let info = metadata(path)
    when info {
        is Ok info_ok {
            return info_ok.size
        }
        is Err info_err {
            ignore(info_err)
            return None
        }
    }
}

// PutObject from a file. The input holds the stream, so it is linear: it is
// handed on whole, and the handler closes the body. The host streams the body
// as it reads it, so the file's size goes with it as `content_length`.
fn upload(bucket: Str, key: Str, path: Path, length: Long?) [S3, Fs, Console] => bucket, key, path, !length {
    let opened = open_read(path)
    when opened {
        is Err opened_err {
            println("open ${path}: ${detach(opened_err)}")
            return None
        }
        is Ok opened_ok {
            let put = waitfor r: Reply<Result<PutObjectOutput, Checked<S3Failure>>> {
                put_object(
                    PutObjectInput { bucket: copy(bucket), key: copy(key), body: opened_ok, content_length: length },
                    r
                )
            }
            when put {
                is Ok put_ok {
                    println("put ${key}: etag ${put_ok.e_tag ?: "?"}")
                }
                is Err put_err {
                    println("put ${key}: ${describe(detach(put_err))}")
                }
            }
        }
    }
}

// GetObject to a file. The output holds the body, so it is linear too: take
// the stream out, and `pipe` copies it into the file and closes both.
fn download(bucket: Str, key: Str, path: Path) [S3, Fs, Console] => bucket, key, path {
    let got = waitfor r: Reply<Result<GetObjectOutput, Checked<S3Failure>>> {
        get_object(GetObjectInput { bucket: copy(bucket), key: copy(key) }, r)
    }
    when got {
        is Err got_err {
            println("get ${key}: ${describe(detach(got_err))}")
            return None
        }
        is Ok got_ok {
            let { body, content_length } = got_ok
            println("get ${key}: ${content_length ?: -1L} bytes")
            let target = open_write(path)
            when target {
                is Err target_err {
                    println("open ${path}: ${detach(target_err)}")
                    let closed = in_close(body)
                    if closed is Err closed_err {
                        ignore(closed_err)
                    }
                    return None
                }
                is Ok target_ok {
                    let copied = waitfor r: Reply<Result<Long, Checked<StreamError>>> {
                        pipe(body, target_ok, r)
                    }
                    when copied {
                        is Ok copied_ok {
                            println("piped ${copied_ok} bytes into ${path}")
                        }
                        is Err copied_err {
                            println("pipe: ${detach(copied_err)}")
                        }
                    }
                }
            }
        }
    }
}

// Puts a file, gets it back into another, and prints what arrived.
fn round_trip(key: Str) [S3, Fs, Console] => key {
    upload("notes", copy(key), path("notes.txt"), size_of(path("notes.txt")))
    download("notes", copy(key), path("back.txt"))
    let back = read_to_str(path("back.txt"))
    when back {
        is Ok back_ok {
            println("back.txt: ${size(back_ok)} bytes")
            print(back_ok)
        }
        is Err back_err {
            println("back.txt: ${detach(back_err)}")
        }
    }
}

// An object store in memory, written the way a test would write one: the
// generated effect is the contract, so any handler of it will do. It reads a
// body it is handed through the `Streams` in scope, as the host glue reads
// one out of the host's table, and answers a body minted in the same place.
handler MemS3 [Streams] for S3 {
    state {
        objects: Mut Map<Str, Bytes> = Mut Map()
    }

    fn put_object(input: PutObjectInput, reply: Reply<Result<PutObjectOutput, Checked<S3Failure>>>) -> None
    => !input, !reply {
        let { bucket, key, body } = input
        let buf = mut_bytes()
        let filled = fill_from(body, buf)
        let closed = in_close(body)
        if closed is Err closed_err2 {
            ignore(closed_err2)
        }
        if filled is Err filled_err {
            reply.send(Err(checked<S3Failure>(AwsError { code: "StreamFailed", message: "${detach(filled_err)}" } ::)))
            return None
        }
        let data: Bytes = buf
        let tag = "\"${size(data)}\""
        put(objects, "${bucket}/${key}", data)
        reply.send(Ok(PutObjectOutput { e_tag: tag }))
    }

    fn get_object(input: GetObjectInput, reply: Reply<Result<GetObjectOutput, Checked<S3Failure>>>) -> None
    => !input, !reply {
        let found = get(objects, "${input.bucket}/${input.key}")
        if found is None {
            reply.send(
                Err(
                    checked<
                        S3Failure
                    >(S3Error { code: "NoSuchKey", message: "The specified key does not exist.", status: 404 } ::)
                )
            )
            return None
        }
        let Some found_some = found
        let data: Bytes = copy(found_some)
        let length = to_long(size(data))
        reply.send(Ok(GetObjectOutput { body: from_bytes(data), content_length: length }))
    }
}

fn main() [use] {
    use StdConsole()
    use MemFs()
    let written = write_str(path("notes.txt"), "hello from Salvo\nsecond line\n")
    if written is Err written_err {
        println("write: ${detach(written_err)}")
        return None
    }

    // 1. The generated recording fake: the body it is handed is closed unread,
    //    and the body it answers with is empty.
    println("-- FakeS3 --")
    if true {
        use FakeS3()
        round_trip("greeting.txt")
        // Without its length a streamed body is refused, by the fake as by
        // the host, so a test finds the mistake before production does.
        upload("notes", "unsized.txt", path("notes.txt"), None)
        println("calls: ${calls()}")
    }

    // 2. A double that keeps what it is given, for a test that needs answers.
    println("-- MemS3 --")
    if true {
        use MemS3()
        round_trip("greeting.txt")
        // A modeled error arrives as `S3Error` with the model's code.
        download("notes", "missing.txt", path("missing.txt"))
    }
}
