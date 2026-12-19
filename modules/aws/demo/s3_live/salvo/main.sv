// Amazon S3 for real, with the bodies as streams: puts a file, gets it back
// into another file, and asks for a key that is not there — through
// `aws/s3/host`'s `HostS3`, the platform's SDK.
//
// Both bodies go through the host's one stream table [stream-table]: the file
// `open_read` minted is the request body the glue reads, and the response body
// the glue registered is what `pipe` copies into the file `open_write` minted —
// without blocking a worker while the network is slow.
//
// Not part of the test suite: it needs the SDKs and a service to talk to. It
// points at `http://localhost:4566` — `local_s3.py` beside it, or LocalStack;
// see ../../README.md. It writes under `out/`.

import aws/
import aws/s3/
import aws/s3/host/
import std/fs/
import std/fs/host/
import std/fs/path/
import std/stream/
import std/stream/host/

fn describe(e: S3Failure) [] -> Str => e {
    when e {
        is AwsError e_awserror {
            return "no answer: ${e_awserror.code}: ${e_awserror.message}"
        }
        is S3Error e_s3error {
            if e_s3error.code is "NoSuchKey" {
                return "no such key (HTTP ${e_s3error.status})"
            }
            return "${e_s3error.code}: ${e_s3error.message}"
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

// PutObject from a file: the stream `open_read` minted is the body, streamed
// as it is read, so the file's size goes with it as `content_length`.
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
                    PutObjectInput {
                        bucket: copy(bucket),
                        key: copy(key),
                        body: opened_ok,
                        content_length: length,
                        content_type: "text/plain"
                    },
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

// GetObject to a file: `pipe` copies the response body into the file without
// blocking a worker, and closes both.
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
            let { body, content_length, content_type } = got_ok
            println("get ${key}: ${content_length ?: -1L} bytes of ${content_type ?: "?"}")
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
                        is Ok n {
                            println("piped ${n} bytes into ${path}")
                        }
                        is Err n {
                            println("pipe: ${detach(n)}")
                        }
                    }
                }
            }
        }
    }
}

fn main() [use] {
    use StdConsole()
    use HostRawStreams()
    use DefaultStreams()
    use HostRawFs()
    use DefaultFs()
    use HostS3(AwsConfig {
        credentials: ProfileCredentials {},
        region: Region { code: "eu-west-1" },
        endpoint: "http://localhost:4566"
    })
    let made = create_dirs(path("out"))
    if made is Err made_err {
        println("create out/: ${detach(made_err)}")
        return None
    }
    let written = write_str(path("out/upload.txt"), "hello from Salvo\nsecond line\n")
    if written is Err written_err {
        println("write: ${detach(written_err)}")
        return None
    }
    upload("salvo-demo", "greeting.txt", path("out/upload.txt"), size_of(path("out/upload.txt")))
    // Without its length a streamed body is refused, and nothing is sent.
    upload("salvo-demo", "unsized.txt", path("out/upload.txt"), None)
    download("salvo-demo", "greeting.txt", path("out/download.txt"))
    let back = read_to_str(path("out/download.txt"))
    when back {
        is Ok text {
            print("out/download.txt says:\n${text}")
        }
        is Err text {
            println("read back: ${detach(text)}")
        }
    }
    // A modeled error arrives as its own arm of `S3Error`.
    download("salvo-demo", "missing.txt", path("out/missing.txt"))
}
