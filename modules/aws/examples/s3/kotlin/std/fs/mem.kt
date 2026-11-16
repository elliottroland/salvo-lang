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
    var files: salvo.platform.std.core.map.MutMap<String, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<String, salvo.platform.std.core.bytes.Bytes>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var reads: salvo.platform.std.core.map.MutMap<Long, MemRead> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Long, MemRead>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    var writes: salvo.platform.std.core.map.MutMap<Long, MemWrite> = salvo.std.core.map.Mut_Map_platform_(mutableListOf<kotlin.Pair<Long, MemWrite>>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    override fun openRead(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            return salvo.Union2.U2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U1<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.NotFound(path = pathText)))))
        }
        val handle: Long = salvo.std.stream.freshHandle()
        val content__1_: salvo.platform.std.core.bytes.Bytes = content!!
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = pathText, data = content__1_, at = 0, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U1<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.InStream(handle = handle)))
    }
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            return salvo.Union2.U2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U1<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.NotFound(path = pathText)))))
        }
        var at: Int = (offset).toInt()
        if ((at < 0)) {
            at = 0
        }
        val content__1_: salvo.platform.std.core.bytes.Bytes = content!!
        val end: Int = salvo.std.core.bytes.sizePlatform_(content__1_)
        if ((at > end)) {
            at = end
        }
        val handle: Long = salvo.std.stream.freshHandle()
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = pathText, data = content__1_, at = at, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U1<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.InStream(handle = handle)))
    }
    override fun openWrite(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val handle: Long = salvo.std.stream.freshHandle()
        val empty: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
        salvo.std.core.map.putPlatform_(writes, handle, MemWrite(path = pathText, buffer = empty), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U1<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.OutStream(handle = handle)))
    }
    override fun openAppend(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val existing: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val start: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
        if ((existing == null)) {
        } else {
            val existing__1_: salvo.platform.std.core.bytes.Bytes = existing!!
            salvo.std.core.bytes.appendPlatform_(start, existing__1_)
        }
        val handle: Long = salvo.std.stream.freshHandle()
        salvo.std.core.map.putPlatform_(writes, handle, MemWrite(path = pathText, buffer = start), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U1<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.OutStream(handle = handle)))
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        val pathText: String = salvo.std.fs.path.toStr(path)
        if (salvo.std.core.map.containsKeyPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            return true
        }
        return salvo.std.fs.mem.fsHasChildren(files, pathText)
    }
    override fun metadata(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            if (salvo.std.fs.mem.fsHasChildren(files, pathText)) {
                return salvo.Union2.U1<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.fs.FileInfo(size = 0L, isDir = true)))
            }
            return salvo.Union2.U2<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U1<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.NotFound(path = pathText)))))
        }
        val content__1_: salvo.platform.std.core.bytes.Bytes = content!!
        return salvo.Union2.U1<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.fs.FileInfo(size = (salvo.std.core.bytes.sizePlatform_(content__1_)).toLong(), isDir = false)))
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun listDir(path: salvo.std.fs.path.Path): salvo.Union2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        if (salvo.std.core.map.containsKeyPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            return salvo.Union2.U2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U4<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.NotADirectory(path = pathText)))))
        }
        if (!(salvo.std.fs.mem.fsHasChildren(files, pathText))) {
            return salvo.Union2.U2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U1<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.NotFound(path = pathText)))))
        }
        val names: salvo.platform.std.core.set.MutSet<String> = salvo.std.core.set.Mut_Set_platform_(mutableListOf<String>(), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        val prefix: String = "${pathText}/"
        val __pass__1_: salvo.std.core.map.MapEntriesIter<String, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.iter(files)
        while (true) {
            val __step__2_: salvo.Union2<salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes>, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapEntriesIter_(__pass__1_)
            when {
                (__step__2_ is salvo.Union2.U1<*, *>) -> {
                    val __emitted__3_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes> = ((__step__2_ as salvo.Union2.U1<*, *>).value as salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes>)
                    val __elem__4_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes> = __emitted__3_
                    val key: String = __elem__4_.key
                    if (salvo.std.core.string.startsWithPlatform_(key, prefix)) {
                        val rest: String = salvo.std.core.string.trimPrefixPlatform_(key, prefix)
                        val cut: Int? = salvo.std.core.string.indexOfPlatform_(rest, "/")
                        var name: String = rest
                        if ((cut != null)) {
                            val cut__5_: Int = cut!!
                            val head: String? = salvo.std.core.string.substrPlatform_(rest, 0, cut__5_)
                            if ((head != null)) {
                                val head__6_: String = head!!
                                name = head__6_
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
        return salvo.Union2.U1<List<String>, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(sorted))
    }
    override fun createDirs(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        return salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(Unit))
    }
    override fun delete(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        if (salvo.std.core.map.containsKeyPlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })) {
            salvo.std.core.map.removePlatform_(files, pathText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            return salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(Unit))
        }
        if (salvo.std.fs.mem.fsHasChildren(files, pathText)) {
            return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U6<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.IoError(path = pathText, message = "directory not empty")))))
        }
        return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U1<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.NotFound(path = pathText)))))
    }
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val fromText: String = salvo.std.fs.path.toStr(from)
        val toText: String = salvo.std.fs.path.toStr(to)
        val content: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.map.getPlatform_(files, fromText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if ((content == null)) {
            return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union7.U1<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>(salvo.std.fs.NotFound(path = fromText)))))
        }
        val content__1_: salvo.platform.std.core.bytes.Bytes = content!!
        val bytes: salvo.platform.std.core.bytes.Bytes = content__1_
        salvo.std.core.map.removePlatform_(files, fromText, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.map.putPlatform_(files, toText, bytes, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union7<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(Unit))
    }
    override fun readLine(s: salvo.std.stream.InStream): String? {
        return salvo.std.fs.mem.memReadLine(reads, s.handle)
    }
    override fun readAll(s: salvo.std.stream.InStream): salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
        return salvo.std.fs.mem.memReadAll(reads, s.handle)
    }
    override fun readBytes(s: salvo.std.stream.InStream, max: Int): salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
        return salvo.std.fs.mem.memReadBytes(reads, s.handle, max)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readTo__InStream_Bytes_Int_(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.Union2<Int, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
        val got: salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = salvo.std.fs.mem.memReadBytes(reads, s.handle, max)
        if ((got is salvo.Union2.U2<*, *>)) {
            val got__1_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            return salvo.Union2.U2<Int, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(got__1_)
        }
        val got__2_: salvo.platform.std.core.bytes.Bytes = ((got as salvo.Union2.U1<*, *>).value as salvo.platform.std.core.bytes.Bytes)
        val data: salvo.platform.std.core.bytes.Bytes = got__2_
        salvo.std.core.bytes.appendPlatform_(buf, data)
        return salvo.Union2.U1<Int, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(salvo.std.core.bytes.sizePlatform_(data)))
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readTo__InStream_Str_(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.string.MutStr): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
        val got: salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = salvo.std.fs.mem.memReadAll(reads, s.handle)
        if ((got is salvo.Union2.U2<*, *>)) {
            val got__1_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(got__1_)
        }
        val got__2_: String = ((got as salvo.Union2.U1<*, *>).value as String)
        val text: String = got__2_
        salvo.std.core.string.appendPlatform_(buf, text)
        return salvo.Union2.U1<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(salvo.std.core.string.byteSizePlatform_(text)))
    }
    override fun readLineTo(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.string.MutStr): Boolean {
        val line: String? = salvo.std.fs.mem.memReadLine(reads, s.handle)
        return when {
            (line != null) -> {
                val line__1_: String = line!!
                salvo.std.core.string.appendPlatform_(buf, line__1_)
                return true
            }
            (line == null) -> {
                return false
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.mem:294:9"))
            }
        }
    }
    override fun position__InStream_(s: salvo.std.stream.InStream): Long {
        return (kotlin.run {
            val __proj__1_: MemRead = salvo.std.fs.mem.memReadState(reads, s.handle)
            __proj__1_.at
        }).toLong()
    }
    override fun close__InStream_(s: salvo.std.stream.InStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
        val open: MemRead = salvo.std.fs.mem.memReadState(reads, s.handle)
        val failed: Boolean = open.failed
        val source: String = open.source
        salvo.std.core.map.removePlatform_(reads, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        if (failed) {
            return salvo.Union2.U2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>(salvo.std.stream.InvalidUtf8(source = source)))))
        }
        return salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(Unit))
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun receive(s: salvo.std.stream.InStream, reply: salvo.SalvoReply) {
        val got: salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = salvo.std.fs.mem.memReadBytes(reads, s.handle, 65536)
        if ((got is salvo.Union2.U2<*, *>)) {
            val got__1_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            val open: MemRead = salvo.std.fs.mem.memReadState(reads, s.handle)
            salvo.std.core.map.removePlatform_(reads, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            reply.send(salvo.Union3.U3<salvo.std.stream.Packet, salvo.std.stream.End, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>(salvo.std.stream.StreamFailed(source = open.source, message = "read failed"))))))
            salvo.std.core.checked.ignore(got__1_)
            null
            return
        }
        val got__2_: salvo.platform.std.core.bytes.Bytes = ((got as salvo.Union2.U1<*, *>).value as salvo.platform.std.core.bytes.Bytes)
        val data: salvo.platform.std.core.bytes.Bytes = got__2_
        if ((salvo.std.core.bytes.sizePlatform_(data) == 0)) {
            salvo.std.core.map.removePlatform_(reads, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
            reply.send(salvo.Union3.U2<salvo.std.stream.Packet, salvo.std.stream.End, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.stream.End()))
            null
            return
        }
        reply.send(salvo.Union3.U1<salvo.std.stream.Packet, salvo.std.stream.End, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(salvo.std.stream.Packet(bytes = data, stream = s))))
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
    override fun position__OutStream_(s: salvo.std.stream.OutStream): Long {
        return (salvo.std.core.bytes.sizePlatform_(kotlin.run {
            val __proj__1_: MemWrite = salvo.std.fs.mem.memWriteState(writes, s.handle)
            __proj__1_.buffer
        })).toLong()
    }
    override fun flush(s: salvo.std.stream.OutStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
        val open: MemWrite = salvo.std.fs.mem.memWriteState(writes, s.handle)
        salvo.std.core.map.putPlatform_(files, open.path, open.buffer, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(Unit))
    }
    override fun close__OutStream_(s: salvo.std.stream.OutStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
        val open: MemWrite = salvo.std.fs.mem.memWriteState(writes, s.handle)
        salvo.std.core.map.putPlatform_(files, open.path, open.buffer, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        salvo.std.core.map.removePlatform_(writes, s.handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U1<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(Unit))
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun fsHasChildren(files: salvo.platform.std.core.map.Map<String, salvo.platform.std.core.bytes.Bytes>, path: String): Boolean {
    val prefix: String = "${path}/"
    val __pass__1_: salvo.std.core.map.MapEntriesIter<String, salvo.platform.std.core.bytes.Bytes> = salvo.std.core.map.iter(files)
    while (true) {
        val __step__2_: salvo.Union2<salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes>, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapEntriesIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes> = ((__step__2_ as salvo.Union2.U1<*, *>).value as salvo.std.core.map.MapEntry<String, salvo.platform.std.core.bytes.Bytes>)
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
                    val __pick1__1_: UByte = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.fs.mem:400:35")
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
    val open: MemRead? = salvo.std.core.map.getPlatform_(reads, handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((open == null)) {
        throw AssertionError(("salvo: " + ("stream handle ${handle} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]") + " at std.fs.mem:427:9"))
    }
    val open__1_: MemRead = open!!
    return MemRead(source = open__1_.source, data = open__1_.data, at = open__1_.at, failed = open__1_.failed)
}

fun memWriteState(writes: salvo.platform.std.core.map.Map<Long, MemWrite>, handle: Long): MemWrite {
    val open: MemWrite? = salvo.std.core.map.getPlatform_(writes, handle, { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    if ((open == null)) {
        throw AssertionError(("salvo: " + ("stream handle ${handle} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]") + " at std.fs.mem:435:9"))
    }
    val open__1_: MemWrite = open!!
    return MemWrite(path = open__1_.path, buffer = open__1_.buffer)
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
                val __pick2__1_: salvo.platform.std.core.bytes.Bytes = __pick2_!!
                __pick2__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.fs.mem:459:42")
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
    val text__2_: String = text!!
    return salvo.std.core.string.trimSuffixPlatform_(text__2_, "\r")
}

fun memReadAll(reads: salvo.platform.std.core.map.MutMap<Long, MemRead>, handle: Long): salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
    val open: MemRead = salvo.std.fs.mem.memReadState(reads, handle)
    val source: String = open.source
    if (open.failed) {
        return salvo.Union2.U2<String, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>(salvo.std.stream.InvalidUtf8(source = source)))))
    }
    val bytes: salvo.platform.std.core.bytes.Bytes = open.data
    val end: Int = salvo.std.core.bytes.sizePlatform_(bytes)
    val rest: salvo.platform.std.core.bytes.Bytes = kotlin.run {
        val __pick3_: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.bytes.slicePlatform_(bytes, open.at, end)
        when {
            (__pick3_ != null) -> {
                val __pick3__1_: salvo.platform.std.core.bytes.Bytes = __pick3_!!
                __pick3__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.fs.mem:486:46")
            }
        }
    }
    val text: String? = salvo.std.core.bytes.strOfBytesPlatform_(rest)
    if ((text == null)) {
        salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = source, data = bytes, at = end, failed = true), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
        return salvo.Union2.U2<String, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>(salvo.std.stream.InvalidUtf8(source = source)))))
    }
    salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = source, data = bytes, at = end, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    val text__2_: String = text!!
    return salvo.Union2.U1<String, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(text__2_))
}

fun memReadBytes(reads: salvo.platform.std.core.map.MutMap<Long, MemRead>, handle: Long, max: Int): salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> {
    val open: MemRead = salvo.std.fs.mem.memReadState(reads, handle)
    val source: String = open.source
    if (open.failed) {
        return salvo.Union2.U2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(salvo.Union2.U1<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>(salvo.std.stream.InvalidUtf8(source = source)))))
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
                val __pick4__1_: salvo.platform.std.core.bytes.Bytes = __pick4_!!
                __pick4__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.fs.mem:516:48")
            }
        }
    }
    salvo.std.core.map.putPlatform_(reads, handle, MemRead(source = source, data = bytes, at = stop, failed = false), { __a0_ -> (__a0_).hashCode().toLong() }, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    return salvo.Union2.U1<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>>(salvo.std.core.result.ok(taken))
}

