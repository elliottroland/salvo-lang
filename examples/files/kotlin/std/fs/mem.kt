package salvo.std.fs.mem

data class MemRead(
    val source: String,
    val data: salvo.platform.std.core.bytes.Bytes,
    val at: Int,
    val failed: Boolean,
)

object __Codec_MemRead_ : salvo.WireCodec<MemRead> {
    override fun enc(v: MemRead, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.source, out)
        salvo.BytesCodec.enc(v.data, out)
        salvo.IntCodec.enc(v.at, out)
        salvo.BoolCodec.enc(v.failed, out)
    }
    override fun dec(inp: salvo.WireIn): MemRead = MemRead(salvo.StrCodec.dec(inp), salvo.BytesCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.BoolCodec.dec(inp))
}

data class MemWrite(
    val path: String,
    val buffer: salvo.platform.std.core.bytes.Bytes,
)

object __Codec_MemWrite_ : salvo.WireCodec<MemWrite> {
    override fun enc(v: MemWrite, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.path, out)
        salvo.BytesCodec.enc(v.buffer, out)
    }
    override fun dec(inp: salvo.WireIn): MemWrite = MemWrite(salvo.StrCodec.dec(inp), salvo.BytesCodec.dec(inp))
}

class MemFs : salvo.std.fs.Fs, salvo.std.stream.Streams {
    var files: salvo.platform.std.core.map.MutMap<String, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.Map_Mut_new_platform_(mutableListOf<kotlin.Pair<String, salvo.platform.std.core.bytes.Bytes>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var reads: salvo.platform.std.core.map.MutMap<Long, MemRead> = salvo.std.core.map.Map_Mut_new_platform_(mutableListOf<kotlin.Pair<Long, MemRead>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var writes: salvo.platform.std.core.map.MutMap<Long, MemWrite> = salvo.std.core.map.Map_Mut_new_platform_(mutableListOf<kotlin.Pair<Long, MemWrite>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    override fun openRead(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.Map_get_platform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.NotFound(salvo.std.fs.NotFound(path = pathText)))), "returned\u001Fstd/fs/mem:120:13\u001Fstd/fs/mem/MemFs.open_read")
        }
        val handle: Long = salvo.std.stream.freshHandle()
        val contentSome: salvo.platform.std.core.bytes.Bytes = content!!
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = pathText, data = contentSome, at = 0, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.InStream(handle = handle)), "returned\u001Fstd/fs/mem:125:9\u001Fstd/fs/mem/MemFs.open_read")
    }
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.Map_get_platform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.NotFound(salvo.std.fs.NotFound(path = pathText)))), "returned\u001Fstd/fs/mem:132:13\u001Fstd/fs/mem/MemFs.open_read_at")
        }
        var at: Int = (offset).toInt()
        if ((at < 0)) {
            at = 0
        }
        val contentSome2: salvo.platform.std.core.bytes.Bytes = content!!
        val end: Int = salvo.std.core.bytes.sizePlatform_(contentSome2)
        if ((at > end)) {
            at = end
        }
        val handle: Long = salvo.std.stream.freshHandle()
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = pathText, data = contentSome2, at = at, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.InStream(handle = handle)), "returned\u001Fstd/fs/mem:148:9\u001Fstd/fs/mem/MemFs.open_read_at")
    }
    override fun openWrite(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val handle: Long = salvo.std.stream.freshHandle()
        val empty: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
        salvo.std.core.map.putPlatform_(writes, handle, MemWrite(path = pathText, buffer = empty), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.OutStream(handle = handle)), "returned\u001Fstd/fs/mem:156:9\u001Fstd/fs/mem/MemFs.open_write")
    }
    override fun openAppend(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val existing: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.Map_get_platform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val start: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
        if ((existing == null)) {
        } else if ((existing != null)) {
            val existingSome: salvo.platform.std.core.bytes.Bytes = existing!!
            salvo.std.core.bytes.appendPlatform_(start, existingSome)
        }
        val handle: Long = salvo.std.stream.freshHandle()
        salvo.std.core.map.putPlatform_(writes, handle, MemWrite(path = pathText, buffer = start), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.OutStream(handle = handle)), "returned\u001Fstd/fs/mem:170:9\u001Fstd/fs/mem/MemFs.open_append")
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        val pathText: String = salvo.std.fs.path.toStr(path)
        if (salvo.std.core.map.containsKeyPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            return true
        }
        return salvo.std.fs.mem.fsHasChildren(files, pathText)
    }
    override fun metadata(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.Map_get_platform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            if (salvo.std.fs.mem.fsHasChildren(files, pathText)) {
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.FileInfo(size = 0L, isDir = true)), "returned\u001Fstd/fs/mem:186:17\u001Fstd/fs/mem/MemFs.metadata")
            }
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.NotFound(salvo.std.fs.NotFound(path = pathText)))), "returned\u001Fstd/fs/mem:188:13\u001Fstd/fs/mem/MemFs.metadata")
        }
        val contentSome3: salvo.platform.std.core.bytes.Bytes = content!!
        return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.fs.FileInfo(size = (salvo.std.core.bytes.sizePlatform_(contentSome3)).toLong(), isDir = false)), "returned\u001Fstd/fs/mem:191:9\u001Fstd/fs/mem/MemFs.metadata")
    }
    override fun listDir(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        if (salvo.std.core.map.containsKeyPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.NotADirectory(salvo.std.fs.NotADirectory(path = pathText)))), "returned\u001Fstd/fs/mem:197:13\u001Fstd/fs/mem/MemFs.list_dir")
        }
        if (!(salvo.std.fs.mem.fsHasChildren(files, pathText))) {
            return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.NotFound(salvo.std.fs.NotFound(path = pathText)))), "returned\u001Fstd/fs/mem:200:13\u001Fstd/fs/mem/MemFs.list_dir")
        }
        val names: salvo.platform.std.core.set.MutSet<String> = salvo.std.core.set.Set_Mut_new_platform_(mutableListOf<String>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val prefix: String = "${pathText}/"
        val __pass__1_: salvo.std.core.map.MapEntriesIter<String, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.iter(files)
        while (true) {
            val __step__2_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes>? = salvo.std.core.map.MapEntriesIter_next(__pass__1_)
            when {
                (__step__2_ != null) -> {
                    val __emitted__3_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes> = __step__2_!!
                    val __elem__4_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes> = __emitted__3_
                    val key: String = __elem__4_.key
                    if (salvo.std.core.string.startsWithPlatform_(key, prefix)) {
                        val rest: String = salvo.std.core.string.trimPrefixPlatform_(key, prefix)
                        val cut: Int? = salvo.std.core.string.Str_index_of_platform_(rest, "/")
                        var name: String = rest
                        if ((cut != null)) {
                            val cutInt: Int = cut!!
                            val head: String? = salvo.std.core.string.Str_substr_platform_(rest, 0, cutInt)
                            if ((head != null)) {
                                val headStr: String = head!!
                                name = headStr
                            }
                        }
                        salvo.std.core.set.addPlatform_(names, name, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
                    }
                }
                else -> {
                    break
                }
            }
        }
        val sorted: List<String> = salvo.std.core.list.sort(salvo.std.core.set.toListPlatform_(names), { __a0_, __a1_ -> salvo.__salvoCompare_(__a0_, __a1_) })
        return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(sorted), "returned\u001Fstd/fs/mem:221:9\u001Fstd/fs/mem/MemFs.list_dir")
    }
    override fun createDirs(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(Unit), "returned\u001Fstd/fs/mem:228:9\u001Fstd/fs/mem/MemFs.create_dirs")
    }
    override fun delete(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        if (salvo.std.core.map.containsKeyPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            salvo.std.core.map.removePlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(Unit), "returned\u001Fstd/fs/mem:235:13\u001Fstd/fs/mem/MemFs.delete")
        }
        if (salvo.std.fs.mem.fsHasChildren(files, pathText)) {
            return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.IoError(salvo.std.fs.IoError(path = pathText, message = "directory not empty")))), "returned\u001Fstd/fs/mem:238:13\u001Fstd/fs/mem/MemFs.delete")
        }
        return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.NotFound(salvo.std.fs.NotFound(path = pathText)))), "returned\u001Fstd/fs/mem:240:9\u001Fstd/fs/mem/MemFs.delete")
    }
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val fromText: String = salvo.std.fs.path.toStr(from)
        val toText: String = salvo.std.fs.path.toStr(to)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.Map_get_platform_(files, fromText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(salvo.std.fs.FsError.NotFound(salvo.std.fs.NotFound(path = fromText)))), "returned\u001Fstd/fs/mem:248:13\u001Fstd/fs/mem/MemFs.rename_path")
        }
        val contentSome4: salvo.platform.std.core.bytes.Bytes = content!!
        val bytes: salvo.platform.std.core.bytes.Bytes = contentSome4
        salvo.std.core.map.removePlatform_(files, fromText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.map.putPlatform_(files, toText, bytes, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(Unit), "returned\u001Fstd/fs/mem:254:9\u001Fstd/fs/mem/MemFs.rename_path")
    }
    override fun readLine(s: salvo.std.stream.InStream): String? {
        return salvo.std.fs.mem.memReadLine(reads, s.handle)
    }
    override fun readAll(s: salvo.std.stream.InStream): salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.fs.mem.memReadAll(reads, s.handle), "returned\u001Fstd/fs/mem:265:9\u001Fstd/fs/mem/MemFs.read_all")
    }
    override fun readBytes(s: salvo.std.stream.InStream, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        return salvo.returnedAt<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.fs.mem.memReadBytes(reads, s.handle, max), "returned\u001Fstd/fs/mem:269:9\u001Fstd/fs/mem/MemFs.read_bytes")
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readToBytes(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val got: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.fs.mem.memReadBytes(reads, s.handle, max)
        return when {
            (got is salvo.std.core.result.Result.Err<*, *>) -> {
                val __trace3_: salvo.Trace? = salvo.traceOf(got)
                val got__1_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Err<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(got__1_), __trace3_), "returned\u001Fstd/fs/mem:280:17\u001Fstd/fs/mem/MemFs.read_to_bytes")
            }
            (got is salvo.std.core.result.Result.Ok<*, *>) -> {
                val gotOk: salvo.platform.std.core.bytes.Bytes = ((got as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
                val data: salvo.platform.std.core.bytes.Bytes = gotOk
                salvo.std.core.bytes.appendPlatform_(buf, data)
                return salvo.returnedAt<salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Ok<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.bytes.sizePlatform_(data)), "returned\u001Fstd/fs/mem:285:17\u001Fstd/fs/mem/MemFs.read_to_bytes")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/mem:278:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readToStr(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.string.MutStr): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val got: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.fs.mem.memReadAll(reads, s.handle)
        return when {
            (got is salvo.std.core.result.Result.Err<*, *>) -> {
                val __trace3_: salvo.Trace? = salvo.traceOf(got)
                val got__1_: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(got__1_), __trace3_), "returned\u001Fstd/fs/mem:294:17\u001Fstd/fs/mem/MemFs.read_to_str")
            }
            (got is salvo.std.core.result.Result.Ok<*, *>) -> {
                val gotOk2: String = ((got as salvo.std.core.result.Result.Ok<*, *>).value as String)
                val text: String = gotOk2
                salvo.std.core.string.Str_append_platform_(buf, text)
                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.string.byteSizePlatform_(text)), "returned\u001Fstd/fs/mem:299:17\u001Fstd/fs/mem/MemFs.read_to_str")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/mem:292:9"))
            }
        }
    }
    override fun readLineTo(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.string.MutStr): Boolean {
        val line: String? = salvo.std.fs.mem.memReadLine(reads, s.handle)
        return when {
            (line != null) -> {
                val lineStr: String = line!!
                salvo.std.core.string.Str_append_platform_(buf, lineStr)
                return true
            }
            (line == null) -> {
                return false
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/mem:306:9"))
            }
        }
    }
    override fun inPosition(s: salvo.std.stream.InStream): Long {
        return (kotlin.run {
            val __proj__1_: MemRead = salvo.std.fs.mem.memReadState(reads, s.handle)
            __proj__1_.at
        }).toLong()
    }
    override fun inClose(s: salvo.std.stream.InStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val open: MemRead = salvo.std.fs.mem.memReadState(reads, s.handle)
        val failed: Boolean = open.failed
        val source: String = open.source
        salvo.std.core.map.removePlatform_(reads, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if (failed) {
            return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(salvo.std.stream.StreamError.InvalidUtf8(salvo.std.stream.InvalidUtf8(source = source)))), "returned\u001Fstd/fs/mem:328:13\u001Fstd/fs/mem/MemFs.in_close")
        }
        return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(Unit), "returned\u001Fstd/fs/mem:330:9\u001Fstd/fs/mem/MemFs.in_close")
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun receive(s: salvo.std.stream.InStream, reply: salvo.SalvoReply) {
        val got: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.fs.mem.memReadBytes(reads, s.handle, 65536)
        when {
            (got is salvo.std.core.result.Result.Err<*, *>) -> {
                val gotErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                val open: MemRead = salvo.std.fs.mem.memReadState(reads, s.handle)
                salvo.std.core.map.removePlatform_(reads, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
                reply.send(salvo.std.stream.Read.Err<salvo.std.stream.Packet, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(salvo.std.stream.StreamError.StreamFailed(salvo.std.stream.StreamFailed(source = open.source, message = "read failed")))))
                salvo.std.core.checked.ignore(gotErr)
                null
                return
            }
            (got is salvo.std.core.result.Result.Ok<*, *>) -> {
                val gotOk3: salvo.platform.std.core.bytes.Bytes = ((got as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
                val data: salvo.platform.std.core.bytes.Bytes = gotOk3
                if ((salvo.std.core.bytes.sizePlatform_(data) == 0)) {
                    salvo.std.core.map.removePlatform_(reads, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
                    reply.send(salvo.std.stream.Read.End<salvo.std.stream.Packet, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.stream.Read_End_()))
                    null
                    return
                }
                reply.send(salvo.std.stream.Read.Ok<salvo.std.stream.Packet, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.stream.Packet(bytes = data, stream = s)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/mem:340:9"))
            }
        }
    }
    override fun fromBytes(data: salvo.platform.std.core.bytes.Bytes): salvo.std.stream.InStream {
        val handle: Long = salvo.std.stream.freshHandle()
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = "<bytes>", data = data, at = 0, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.std.stream.InStream(handle = handle)
    }
    override fun write(s: salvo.std.stream.OutStream, text: String): Long {
        return salvo.std.fs.mem.memAppend(writes, s.handle, salvo.std.core.bytes.toBytesPlatform_(text))
    }
    override fun writeLine(s: salvo.std.stream.OutStream, text: String): Long {
        return salvo.std.fs.mem.memAppend(writes, s.handle, salvo.std.core.bytes.toBytesPlatform_("${text}\n"))
    }
    override fun writeBytes(s: salvo.std.stream.OutStream, data: salvo.platform.std.core.bytes.Bytes): Long {
        return salvo.std.fs.mem.memAppend(writes, s.handle, data)
    }
    override fun outPosition(s: salvo.std.stream.OutStream): Long {
        return (salvo.std.core.bytes.sizePlatform_(kotlin.run {
            val __proj__1_: MemWrite = salvo.std.fs.mem.memWriteState(writes, s.handle)
            __proj__1_.buffer
        })).toLong()
    }
    override fun flush(s: salvo.std.stream.OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val open: MemWrite = salvo.std.fs.mem.memWriteState(writes, s.handle)
        salvo.std.core.map.putPlatform_(files, open.path, open.buffer, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(Unit), "returned\u001Fstd/fs/mem:389:9\u001Fstd/fs/mem/MemFs.flush")
    }
    override fun outClose(s: salvo.std.stream.OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val open: MemWrite = salvo.std.fs.mem.memWriteState(writes, s.handle)
        salvo.std.core.map.putPlatform_(files, open.path, open.buffer, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.map.removePlatform_(writes, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(Unit), "returned\u001Fstd/fs/mem:396:9\u001Fstd/fs/mem/MemFs.out_close")
    }
}

fun fsHasChildren(files: salvo.platform.std.core.map.Map<String, salvo.platform.std.core.bytes.Bytes>, path: String): Boolean {
    val prefix: String = "${path}/"
    val __pass__1_: salvo.std.core.map.MapEntriesIter<String, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.iter(files)
    while (true) {
        val __step__2_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes>? = salvo.std.core.map.MapEntriesIter_next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes> = __step__2_!!
                val __elem__4_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes> = __emitted__3_
                val key: String = __elem__4_.key
                if (salvo.std.core.string.startsWithPlatform_(key, prefix)) {
                    return true
                }
            }
            else -> {
                break
            }
        }
    }
    return false
}

fun memFindNewline(data: salvo.platform.std.core.bytes.Bytes, from: Int): Int {
    val end: Int = salvo.std.core.bytes.sizePlatform_(data)
    var i: Int = from
    while (true) {
        if (!((i < end))) {
            break
        }
        if (((kotlin.run {
            val __pick1_: UByte? = salvo.std.core.bytes.getPlatform_(data, i)
            when {
                (__pick1_ != null) -> {
                    val __kept1_: UByte = __pick1_!!
                    __kept1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/fs/mem:418:35")
                }
            }
        }).toInt() == 10)) {
            return i
        }
        i = (i + 1)
    }
    return end
}

fun memAppend(writes: salvo.platform.std.core.map.MutMap<Long, MemWrite>, handle: Long, data: salvo.platform.std.core.bytes.Bytes): Long {
    val open: MemWrite = salvo.std.fs.mem.memWriteState(writes, handle)
    val grown: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>(open.buffer))
    salvo.std.core.bytes.appendPlatform_(grown, data)
    val buffer: salvo.platform.std.core.bytes.Bytes = grown
    salvo.std.core.map.putPlatform_(writes, handle, MemWrite(path = open.path, buffer = buffer), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    return (salvo.std.core.bytes.sizePlatform_(data)).toLong()
}

fun memReadState(reads: salvo.platform.std.core.map.Map<Long, MemRead>, handle: Long): MemRead {
    val open: MemRead? = salvo.std.core.map.Map_get_platform_(reads, handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((open == null)) {
        throw AssertionError(("salvo: " + ("stream handle ${handle} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]") + " at std/fs/mem:445:9"))
    }
    val openSome: MemRead = open!!
    return MemRead(source = openSome.source, data = openSome.data, at = openSome.at, failed = openSome.failed)
}

fun memWriteState(writes: salvo.platform.std.core.map.Map<Long, MemWrite>, handle: Long): MemWrite {
    val open: MemWrite? = salvo.std.core.map.Map_get_platform_(writes, handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((open == null)) {
        throw AssertionError(("salvo: " + ("stream handle ${handle} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]") + " at std/fs/mem:454:9"))
    }
    val openSome2: MemWrite = open!!
    return MemWrite(path = openSome2.path, buffer = openSome2.buffer)
}

fun memReadLine(reads: salvo.platform.std.core.map.MutMap<Long, MemRead>, handle: Long): String? {
    val open: MemRead = salvo.std.fs.mem.memReadState(reads, handle)
    if (open.failed) {
        return null
    }
    val at: Int = open.at
    val bytes: salvo.platform.std.core.bytes.Bytes = open.data
    val end: Int = salvo.std.core.bytes.sizePlatform_(bytes)
    if ((at >= end)) {
        return null
    }
    val stop: Int = salvo.std.fs.mem.memFindNewline(bytes, at)
    val line: salvo.platform.std.core.bytes.Bytes = kotlin.run {
        val __pick2_: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.bytes.slicePlatform_(bytes, at, stop)
        when {
            (__pick2_ != null) -> {
                val __kept2_: salvo.platform.std.core.bytes.Bytes = __pick2_!!
                __kept2_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std/fs/mem:479:42")
            }
        }
    }
    var nextAt: Int = stop
    if ((stop < end)) {
        nextAt = (stop + 1)
    }
    val text: String? = salvo.std.core.bytes.strOfBytesPlatform_(line)
    if ((text == null)) {
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = open.source, data = bytes, at = nextAt, failed = true), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return null
    }
    salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = open.source, data = bytes, at = nextAt, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    val textSome: String = text!!
    return salvo.std.core.string.trimSuffixPlatform_(textSome, "\r")
}

fun memReadAll(reads: salvo.platform.std.core.map.MutMap<Long, MemRead>, handle: Long): salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
    val open: MemRead = salvo.std.fs.mem.memReadState(reads, handle)
    val source: String = open.source
    if (open.failed) {
        return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Err<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(salvo.std.stream.StreamError.InvalidUtf8(salvo.std.stream.InvalidUtf8(source = source)))), "returned\u001Fstd/fs/mem:503:9\u001Fstd/fs/mem/mem_read_all")
    }
    val bytes: salvo.platform.std.core.bytes.Bytes = open.data
    val end: Int = salvo.std.core.bytes.sizePlatform_(bytes)
    val rest: salvo.platform.std.core.bytes.Bytes = kotlin.run {
        val __pick3_: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.bytes.slicePlatform_(bytes, open.at, end)
        when {
            (__pick3_ != null) -> {
                val __kept3_: salvo.platform.std.core.bytes.Bytes = __pick3_!!
                __kept3_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std/fs/mem:507:46")
            }
        }
    }
    val text: String? = salvo.std.core.bytes.strOfBytesPlatform_(rest)
    if ((text == null)) {
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = source, data = bytes, at = end, failed = true), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Err<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(salvo.std.stream.StreamError.InvalidUtf8(salvo.std.stream.InvalidUtf8(source = source)))), "returned\u001Fstd/fs/mem:511:9\u001Fstd/fs/mem/mem_read_all")
    }
    salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = source, data = bytes, at = end, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    val t: String = text!!
    return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Ok<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(t), "returned\u001Fstd/fs/mem:515:5\u001Fstd/fs/mem/mem_read_all")
}

fun memReadBytes(reads: salvo.platform.std.core.map.MutMap<Long, MemRead>, handle: Long, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
    val open: MemRead = salvo.std.fs.mem.memReadState(reads, handle)
    val source: String = open.source
    if (open.failed) {
        return salvo.returnedAt<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Err<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(salvo.std.stream.StreamError.InvalidUtf8(salvo.std.stream.InvalidUtf8(source = source)))), "returned\u001Fstd/fs/mem:527:9\u001Fstd/fs/mem/mem_read_bytes")
    }
    val bytes: salvo.platform.std.core.bytes.Bytes = open.data
    var stop: Int = (open.at + max)
    if ((max < 0)) {
        stop = open.at
    }
    val end: Int = salvo.std.core.bytes.sizePlatform_(bytes)
    if ((stop > end)) {
        stop = end
    }
    val taken: salvo.platform.std.core.bytes.Bytes = kotlin.run {
        val __pick4_: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.bytes.slicePlatform_(bytes, open.at, stop)
        when {
            (__pick4_ != null) -> {
                val __kept4_: salvo.platform.std.core.bytes.Bytes = __pick4_!!
                __kept4_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std/fs/mem:538:48")
            }
        }
    }
    salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = source, data = bytes, at = stop, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    return salvo.returnedAt<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>>(salvo.std.core.result.Result.Ok<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(taken), "returned\u001Fstd/fs/mem:540:5\u001Fstd/fs/mem/mem_read_bytes")
}

