package salvo.main

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun kindName__FsError_(kind: salvo.std.fs.FsError): String {
    if ((kind is salvo.std.fs.FsError.NotFound)) {
        val kind__1_: salvo.std.fs.NotFound = ((kind as salvo.std.fs.FsError.NotFound).value as salvo.std.fs.NotFound)
        return "not found"
    }
    if ((kind is salvo.std.fs.FsError.NotADirectory)) {
        val kind__2_: salvo.std.fs.NotADirectory = ((kind as salvo.std.fs.FsError.NotADirectory).value as salvo.std.fs.NotADirectory)
        return "not a directory"
    }
    if ((kind is salvo.std.fs.FsError.PathEscapes)) {
        val kind__3_: salvo.std.fs.PathEscapes = ((kind as salvo.std.fs.FsError.PathEscapes).value as salvo.std.fs.PathEscapes)
        return "escapes the sandbox"
    }
    if ((kind is salvo.std.fs.FsError.Streaming)) {
        val kind__4_: salvo.std.fs.Streaming = ((kind as salvo.std.fs.FsError.Streaming).value as salvo.std.fs.Streaming)
        return salvo.main.kindName__StreamError_(kind__4_.error)
    }
    return "other"
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun kindName__StreamError_(kind: salvo.std.stream.StreamError): String {
    if ((kind is salvo.std.stream.StreamError.InvalidUtf8)) {
        val kind__1_: salvo.std.stream.InvalidUtf8 = ((kind as salvo.std.stream.StreamError.InvalidUtf8).value as salvo.std.stream.InvalidUtf8)
        return "not valid UTF-8"
    }
    return "other"
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun workflow(fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams) {
    val wrote: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.writeStr(fs_, streams_, salvo.std.fs.path.path("notes.txt"), "alpha\nbeta\ngamma\n")
    when {
        (wrote is salvo.std.core.result.Result.Ok<*, *>) -> {
            val wrote__1_: Long = ((wrote as salvo.std.core.result.Result.Ok<*, *>).value as Long)
            salvo.std.core.console.println__Str_(console_, "wrote ${wrote__1_} bytes")
        }
        (wrote is salvo.std.core.result.Result.Err<*, *>) -> {
            val wrote__2_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((wrote as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "write failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(wrote__2_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:70:5"))
        }
    }
    val text: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.readToStr(fs_, streams_, salvo.std.fs.path.path("notes.txt"))
    when {
        (text is salvo.std.core.result.Result.Ok<*, *>) -> {
            val text__3_: String = ((text as salvo.std.core.result.Result.Ok<*, *>).value as String)
            salvo.std.core.console.println__Str_(console_, "read back ${salvo.std.core.string.byteSizePlatform_(text__3_)} bytes")
        }
        (text is salvo.std.core.result.Result.Err<*, *>) -> {
            val text__4_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((text as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "read failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(text__4_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:79:5"))
        }
    }
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openRead(salvo.std.fs.path.path("notes.txt"))
    when {
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val opened__5_: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val p: salvo.std.stream.Lines = salvo.std.stream.lines(opened__5_)
            while (true) {
                val __step__7_: salvo.Union2<String, salvo.std.core.iterator.Finished> = salvo.std.stream.next__Lines_(streams_, p)
                when {
                    (__step__7_ is salvo.Union2.U1<*, *>) -> {
                        val __emitted__8_: String = ((__step__7_ as salvo.Union2.U1<*, *>).value as String)
                        val line: String = __emitted__8_
                        salvo.std.core.console.println__Str_(console_, "line: ${line}")
                    }
                    else -> {
                        break
                    }
                }
            }
            val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.stream.close__Lines_(streams_, p)
            if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                val closed__9_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(closed__9_))}")
            }
        }
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val opened__10_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "open failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(opened__10_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:92:5"))
        }
    }
    val out: salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openAppend(salvo.std.fs.path.path("notes.txt"))
    when {
        (out is salvo.std.core.result.Result.Ok<*, *>) -> {
            val out__11_: salvo.std.stream.OutStream = ((out as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.OutStream)
            val w: salvo.std.stream.OutStream = out__11_
            val at: Long = streams_.position__OutStream_(w)
            val n: Long = streams_.writeLine(w, "delta")
            salvo.std.core.console.println__Str_(console_, "appended ${n} bytes at offset ${at}")
            val shut: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__OutStream_(w)
            if ((shut is salvo.std.core.result.Result.Err<*, *>)) {
                val shut__12_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((shut as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(shut__12_))}")
            }
            val resumed: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openReadAt(salvo.std.fs.path.path("notes.txt"), at)
            when {
                (resumed is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val resumed__13_: salvo.std.stream.InStream = ((resumed as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
                    val s: salvo.std.stream.InStream = resumed__13_
                    val line: String? = streams_.readLine(s)
                    when {
                        (line != null) -> {
                            val line__14_: String = line!!
                            salvo.std.core.console.println__Str_(console_, "at ${at}: ${line__14_}")
                        }
                        (line == null) -> {
                            salvo.std.core.console.println__Str_(console_, "at ${at}: end of file")
                        }
                        else -> {
                            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:133:21"))
                        }
                    }
                    val done: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__InStream_(s)
                    if ((done is salvo.std.core.result.Result.Err<*, *>)) {
                        val done__15_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((done as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                        salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(done__15_))}")
                    }
                }
                (resumed is salvo.std.core.result.Result.Err<*, *>) -> {
                    val resumed__16_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((resumed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
                    salvo.std.core.console.println__Str_(console_, "reopen failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(resumed__16_))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:129:13"))
                }
            }
        }
        (out is salvo.std.core.result.Result.Err<*, *>) -> {
            val out__17_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((out as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "append failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(out__17_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:112:5"))
        }
    }
    val bin: salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openWrite(salvo.std.fs.path.path("raw.bin"))
    when {
        (bin is salvo.std.core.result.Result.Ok<*, *>) -> {
            val bin__18_: salvo.std.stream.OutStream = ((bin as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.OutStream)
            val w: salvo.std.stream.OutStream = bin__18_
            val data: salvo.platform.std.core.bytes.Bytes = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>((0).toUByte(), (255).toUByte(), (200).toUByte()))
            val n: Long = streams_.writeBytes(w, data)
            val m: Long = streams_.write(w, "hé")
            salvo.std.core.console.println__Str_(console_, "wrote ${n} raw bytes and ${m} encoded")
            val shut: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__OutStream_(w)
            if ((shut is salvo.std.core.result.Result.Err<*, *>)) {
                val shut__19_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((shut as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(shut__19_))}")
            }
        }
        (bin is salvo.std.core.result.Result.Err<*, *>) -> {
            val bin__20_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((bin as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "raw open failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(bin__20_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:161:5"))
        }
    }
    val raw: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openRead(salvo.std.fs.path.path("raw.bin"))
    when {
        (raw is salvo.std.core.result.Result.Ok<*, *>) -> {
            val raw__21_: salvo.std.stream.InStream = ((raw as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val s: salvo.std.stream.InStream = raw__21_
            val head: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.readBytes(s, 3)
            when {
                (head is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val head__22_: salvo.platform.std.core.bytes.Bytes = ((head as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
                    salvo.std.core.console.println__Str_(console_, "first three: ${salvo.std.core.bytes.toStrPlatform_(head__22_)} = ${salvo.std.core.bytes.toHexPlatform_(head__22_)}")
                }
                (head is salvo.std.core.result.Result.Err<*, *>) -> {
                    val head__23_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((head as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                    salvo.std.core.console.println__Str_(console_, "byte read failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(head__23_))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:184:13"))
                }
            }
            val tail: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.readAll(s)
            when {
                (tail is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val tail__24_: String = ((tail as salvo.std.core.result.Result.Ok<*, *>).value as String)
                    salvo.std.core.console.println__Str_(console_, "the rest, as text: ${tail__24_}")
                }
                (tail is salvo.std.core.result.Result.Err<*, *>) -> {
                    val tail__25_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((tail as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                    salvo.std.core.console.println__Str_(console_, "decode failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(tail__25_))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:195:13"))
                }
            }
            val done: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__InStream_(s)
            if ((done is salvo.std.core.result.Result.Err<*, *>)) {
                val done__26_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((done as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(done__26_))}")
            }
        }
        (raw is salvo.std.core.result.Result.Err<*, *>) -> {
            val raw__27_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((raw as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "raw read failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(raw__27_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:180:5"))
        }
    }
    val split: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openReadAt(salvo.std.fs.path.path("raw.bin"), 5L)
    when {
        (split is salvo.std.core.result.Result.Ok<*, *>) -> {
            val split__28_: salvo.std.stream.InStream = ((split as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val s: salvo.std.stream.InStream = split__28_
            val broken: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.readAll(s)
            when {
                (broken is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val broken__29_: String = ((broken as salvo.std.core.result.Result.Ok<*, *>).value as String)
                    salvo.std.core.console.println__Str_(console_, "unexpected: ${broken__29_} decoded")
                }
                (broken is salvo.std.core.result.Result.Err<*, *>) -> {
                    val broken__30_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((broken as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                    salvo.std.core.console.println__Str_(console_, "mid-character: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(broken__30_))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:221:13"))
                }
            }
            val done: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__InStream_(s)
            when {
                (done is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val done__31_: Unit = ((done as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                    salvo.std.core.console.println__Str_(console_, "unexpected: the failure was not recorded")
                }
                (done is salvo.std.core.result.Result.Err<*, *>) -> {
                    val done__32_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((done as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                    salvo.std.core.console.println__Str_(console_, "and again at close: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(done__32_))}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:230:13"))
                }
            }
        }
        (split is salvo.std.core.result.Result.Err<*, *>) -> {
            val split__33_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((split as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "split open failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(split__33_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:217:5"))
        }
    }
    val held: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openRead(salvo.std.fs.path.path("raw.bin"))
    when {
        (held is salvo.std.core.result.Result.Ok<*, *>) -> {
            val held__34_: salvo.std.stream.InStream = ((held as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val s: salvo.std.stream.InStream = held__34_
            val buf: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
            var steps: Int = 0
            var moved: Int = 0
            var reading: Boolean = true
            while (true) {
                if (!(reading)) {
                    break
                }
                salvo.std.core.bytes.clearPlatform_(buf)
                val got: salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.readTo__InStream_Bytes_Int_(s, buf, 4)
                when {
                    (got is salvo.std.core.result.Result.Ok<*, *>) -> {
                        val got__35_: Int = ((got as salvo.std.core.result.Result.Ok<*, *>).value as Int)
                        val n: Int = got__35_
                        if ((n == 0)) {
                            reading = false
                        } else {
                            steps = (steps + 1)
                            moved = (moved + n)
                        }
                    }
                    (got is salvo.std.core.result.Result.Err<*, *>) -> {
                        val got__36_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                        salvo.std.core.console.println__Str_(console_, "fill failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(got__36_))}")
                        reading = false
                    }
                    else -> {
                        throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:259:17"))
                    }
                }
            }
            salvo.std.core.console.println__Str_(console_, "filled ${moved} bytes in ${steps} reads, one buffer")
            val done: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__InStream_(s)
            if ((done is salvo.std.core.result.Result.Err<*, *>)) {
                val done__37_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((done as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(done__37_))}")
            }
        }
        (held is salvo.std.core.result.Result.Err<*, *>) -> {
            val held__38_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((held as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "fill open failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(held__38_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:249:5"))
        }
    }
    val lined: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.openRead(salvo.std.fs.path.path("notes.txt"))
    when {
        (lined is salvo.std.core.result.Result.Ok<*, *>) -> {
            val lined__39_: salvo.std.stream.InStream = ((lined as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val s: salvo.std.stream.InStream = lined__39_
            val line: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>())
            var longest: Int = 0
            var reading: Boolean = true
            while (true) {
                if (!(reading)) {
                    break
                }
                salvo.std.core.string.clearPlatform_(line)
                if (streams_.readLineTo(s, line)) {
                    if ((salvo.std.core.string.sizePlatform_(line.toString()) > longest)) {
                        longest = salvo.std.core.string.sizePlatform_(line.toString())
                    }
                } else {
                    reading = false
                }
            }
            salvo.std.core.console.println__Str_(console_, "longest line: ${longest} characters")
            val done: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.close__InStream_(s)
            if ((done is salvo.std.core.result.Result.Err<*, *>)) {
                val done__40_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((done as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(done__40_))}")
            }
        }
        (lined is salvo.std.core.result.Result.Err<*, *>) -> {
            val lined__41_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((lined as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "lines open failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(lined__41_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:288:5"))
        }
    }
    val ch: salvo.std.core.result.Result<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.openChunks(fs_, streams_, salvo.std.fs.path.path("raw.bin"), 4)
    when {
        (ch is salvo.std.core.result.Result.Ok<*, *>) -> {
            val ch__42_: salvo.std.stream.Chunks = ((ch as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.Chunks)
            val p: salvo.std.core.result.Result<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.core.result.Result.Ok<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(ch__42_)
            var seen: Int = 0
            while (true) {
                val __step__44_: salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.iterator.Finished> = salvo.std.stream.next__Chunks_(streams_, ((p as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.Chunks))
                when {
                    (__step__44_ is salvo.Union2.U1<*, *>) -> {
                        val __emitted__45_: salvo.platform.std.core.bytes.Bytes = ((__step__44_ as salvo.Union2.U1<*, *>).value as salvo.platform.std.core.bytes.Bytes)
                        val chunk: salvo.platform.std.core.bytes.Bytes = __emitted__45_
                        seen = (seen + salvo.std.core.bytes.sizePlatform_(chunk))
                    }
                    else -> {
                        break
                    }
                }
            }
            salvo.std.core.console.println__Str_(console_, "chunks saw ${seen} bytes")
            val done: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.stream.close__Chunks_(streams_, ((p as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.Chunks))
            if ((done is salvo.std.core.result.Result.Err<*, *>)) {
                val done__46_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((done as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                salvo.std.core.console.println__Str_(console_, "close failed: ${salvo.main.kindName__StreamError_(salvo.std.core.checked.detach(done__46_))}")
            }
        }
        (ch is salvo.std.core.result.Result.Err<*, *>) -> {
            val ch__47_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((ch as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "chunks failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(ch__47_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:319:5"))
        }
    }
    val copied: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.copyFile(fs_, streams_, salvo.std.fs.path.path("notes.txt"), salvo.std.fs.path.path("notes-copy.txt"))
    when {
        (copied is salvo.std.core.result.Result.Ok<*, *>) -> {
            val copied__48_: Long = ((copied as salvo.std.core.result.Result.Ok<*, *>).value as Long)
            salvo.std.core.console.println__Str_(console_, "copied ${copied__48_} bytes")
        }
        (copied is salvo.std.core.result.Result.Err<*, *>) -> {
            val copied__49_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((copied as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "copy failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(copied__49_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:341:5"))
        }
    }
    val whole: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.readToBytes(fs_, streams_, salvo.std.fs.path.path("raw.bin"))
    when {
        (whole is salvo.std.core.result.Result.Ok<*, *>) -> {
            val whole__50_: salvo.platform.std.core.bytes.Bytes = ((whole as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
            salvo.std.core.console.println__Str_(console_, "raw.bin is ${salvo.std.core.bytes.sizePlatform_(whole__50_)} bytes: ${salvo.std.core.bytes.toHexPlatform_(whole__50_)}")
        }
        (whole is salvo.std.core.result.Result.Err<*, *>) -> {
            val whole__51_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((whole as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "byte read failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(whole__51_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:350:5"))
        }
    }
    val failures: salvo.platform.std.core.list.MutList<salvo.std.fs.FsError> = mutableListOf<salvo.std.fs.FsError>()
    val missing: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.readToStr(fs_, streams_, salvo.std.fs.path.path("nope.txt"))
    when {
        (missing is salvo.std.core.result.Result.Ok<*, *>) -> {
            val missing__52_: String = ((missing as salvo.std.core.result.Result.Ok<*, *>).value as String)
            salvo.std.core.console.println__Str_(console_, "unexpected: ${missing__52_}")
        }
        (missing is salvo.std.core.result.Result.Err<*, *>) -> {
            val missing__53_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((missing as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.list.addPlatform_(failures, salvo.std.core.checked.detach(missing__53_))
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:364:5"))
        }
    }
    val notADir: salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.listDir(salvo.std.fs.path.path("notes.txt"))
    when {
        (notADir is salvo.std.core.result.Result.Ok<*, *>) -> {
            val notADir__54_: List<String> = ((notADir as salvo.std.core.result.Result.Ok<*, *>).value as List<String>)
            salvo.std.core.console.println__Str_(console_, "unexpected: ${salvo.std.core.list.toStr(notADir__54_, { __a0_ -> __a0_ })}")
        }
        (notADir is salvo.std.core.result.Result.Err<*, *>) -> {
            val notADir__55_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((notADir as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.list.addPlatform_(failures, salvo.std.core.checked.detach(notADir__55_))
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:373:5"))
        }
    }
    salvo.std.core.console.println__Str_(console_, "failures: ${salvo.std.core.list.sizePlatform_(failures)}")
    for (kind in salvo.platform.std.core.list.each(failures)) {
        salvo.std.core.console.println__Str_(console_, "  ${salvo.main.kindName__FsError_(kind)}")
    }
    for (name in salvo.platform.std.core.list.each(salvo.std.core.list.List__T_TArray_("notes.txt", mutableListOf<String>("notes-copy.txt", "raw.bin")))) {
        val gone: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.delete(salvo.std.fs.path.path(name))
        if ((gone is salvo.std.core.result.Result.Err<*, *>)) {
            val gone__56_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((gone as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "delete failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(gone__56_))}")
        }
    }
    salvo.std.core.console.println__Str_(console_, "cleaned up")
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun sandboxEdges(fs_: salvo.std.fs.Fs, console_: salvo.std.core.console.Console, streams_: salvo.std.stream.Streams) {
    val inside: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.writeStr(fs_, streams_, salvo.std.fs.path.path("sub/../probe.txt"), "inside\n")
    when {
        (inside is salvo.std.core.result.Result.Ok<*, *>) -> {
            val inside__1_: Long = ((inside as salvo.std.core.result.Result.Ok<*, *>).value as Long)
            salvo.std.core.console.println__Str_(console_, "through `..`: wrote ${inside__1_} bytes")
        }
        (inside is salvo.std.core.result.Result.Err<*, *>) -> {
            val inside__2_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((inside as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "through `..`: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(inside__2_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:402:5"))
        }
    }
    val up: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.readToStr(fs_, streams_, salvo.std.fs.path.path("../secret.txt"))
    when {
        (up is salvo.std.core.result.Result.Ok<*, *>) -> {
            val up__3_: String = ((up as salvo.std.core.result.Result.Ok<*, *>).value as String)
            salvo.std.core.console.println__Str_(console_, "unexpected: read outside the sandbox")
        }
        (up is salvo.std.core.result.Result.Err<*, *>) -> {
            val up__4_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((up as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "climbing out: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(up__4_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:411:5"))
        }
    }
    val absolute: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = salvo.std.fs.readToStr(fs_, streams_, salvo.std.fs.path.path("/etc/hosts"))
    when {
        (absolute is salvo.std.core.result.Result.Ok<*, *>) -> {
            val absolute__5_: String = ((absolute as salvo.std.core.result.Result.Ok<*, *>).value as String)
            salvo.std.core.console.println__Str_(console_, "unexpected: an absolute path resolved")
        }
        (absolute is salvo.std.core.result.Result.Err<*, *>) -> {
            val absolute__6_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((absolute as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
            salvo.std.core.console.println__Str_(console_, "absolute path: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(absolute__6_))}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:420:5"))
        }
    }
    val probe: salvo.std.fs.path.Path = salvo.std.fs.path.path("probe.txt")
    salvo.std.core.console.println__Str_(console_, "probe still there: ${fs_.exists(probe)}")
    val gone: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = fs_.delete(probe)
    if ((gone is salvo.std.core.result.Result.Err<*, *>)) {
        val gone__7_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((gone as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
        salvo.std.core.console.println__Str_(console_, "delete failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(gone__7_))}")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    salvo.SalvoSched.setProtocols(kotlin.collections.listOf(kotlin.Pair("Faults", salvo.std.core.actor.__PROTO_Faults_)))
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val __use__3_: salvo.std.stream.host.HostRawStreams = salvo.std.stream.host.HostRawStreams()
    val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__4_: salvo.std.stream.host.RawStreams = salvo.std.stream.host.__Mon_RawStreams_(__use__3_, __lock___use__3__)
    val __use__5_: salvo.std.stream.host.DefaultStreams = salvo.std.stream.host.DefaultStreams(__handle__4_)
    val __lock___use__5__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__6_: salvo.std.stream.Streams = salvo.std.stream.__Mon_Streams_(__use__5_, __lock___use__5__)
    val __use__7_: salvo.std.fs.host.__Platform_HostRawFs_ = salvo.std.fs.host.__Platform_HostRawFs_()
    val __lock___use__7__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__8_: salvo.std.fs.host.RawFs = salvo.std.fs.host.__Mon_RawFs_(__use__7_, __lock___use__7__)
    val __use__9_: salvo.std.fs.host.DefaultFs = salvo.std.fs.host.DefaultFs(__handle__8_, __handle__6_)
    val __lock___use__9__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__10_: salvo.std.fs.Fs = salvo.std.fs.__Mon_Fs_(__use__9_, __lock___use__9__)
    val root: salvo.std.fs.path.Path = salvo.std.fs.path.path("tmp/files-example")
    val made: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = __handle__10_.createDirs(root)
    if ((made is salvo.std.core.result.Result.Err<*, *>)) {
        val made__11_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((made as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
        salvo.std.core.console.println__Str_(__handle__2_, "cannot create the working directory: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(made__11_))}")
        null
        return
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- the real filesystem, scoped to one directory --")
    kotlin.run {
        val __use__12_: salvo.std.fs.restricted.RestrictedFs = salvo.std.fs.restricted.RestrictedFs(root = root, __handle__10_, __handle__6_)
        val __lock___use__12__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__13_: salvo.std.fs.Fs = salvo.std.fs.__Mon_Fs_(__use__12_, __lock___use__12__)
        salvo.main.workflow(__handle__13_, __handle__2_, __handle__6_)
        salvo.main.sandboxEdges(__handle__13_, __handle__2_, __handle__6_)
    }
    val gone: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> = __handle__10_.delete(root)
    if ((gone is salvo.std.core.result.Result.Err<*, *>)) {
        val gone__14_: salvo.std.core.checked.Checked<salvo.std.fs.FsError> = ((gone as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.fs.FsError>)
        salvo.std.core.console.println__Str_(__handle__2_, "cleanup failed: ${salvo.main.kindName__FsError_(salvo.std.core.checked.detach(gone__14_))}")
    }
    salvo.std.core.console.println__Str_(__handle__2_, "-- the same code, with no disk at all --")
    kotlin.run {
        val __use__15_: salvo.std.fs.mem.MemFs = salvo.std.fs.mem.MemFs()
        val __lock___use__15__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__16_: salvo.std.fs.Fs = salvo.std.fs.__Mon_Fs_(__use__15_, __lock___use__15__)
        val __handle__17_: salvo.std.stream.Streams = salvo.std.stream.__Mon_Streams_(__use__15_, __lock___use__15__)
        salvo.main.workflow(__handle__16_, __handle__2_, __handle__17_)
    }
}

