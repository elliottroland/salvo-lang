package salvo.std.fs


// Factories for the host: one per arm of the union [platform-factory].
object FsErrors {
    fun notFound(value: NotFound): salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming> = salvo.Union7.U1(value)
    fun permissionDenied(value: PermissionDenied): salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming> = salvo.Union7.U2(value)
    fun alreadyExists(value: AlreadyExists): salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming> = salvo.Union7.U3(value)
    fun notADirectory(value: NotADirectory): salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming> = salvo.Union7.U4(value)
    fun pathEscapes(value: PathEscapes): salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming> = salvo.Union7.U5(value)
    fun ioError(value: IoError): salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming> = salvo.Union7.U6(value)
    fun streaming(value: Streaming): salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming> = salvo.Union7.U7(value)
}

data class NotFound(
    val path: String,
)

object __Codec_NotFound_ : salvo.WireCodec<NotFound> {
    override fun enc(v: NotFound, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.path, out)
    }
    override fun dec(inp: salvo.WireIn): NotFound = NotFound(salvo.StrCodec.dec(inp))
}

data class PermissionDenied(
    val path: String,
)

object __Codec_PermissionDenied_ : salvo.WireCodec<PermissionDenied> {
    override fun enc(v: PermissionDenied, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.path, out)
    }
    override fun dec(inp: salvo.WireIn): PermissionDenied = PermissionDenied(salvo.StrCodec.dec(inp))
}

data class AlreadyExists(
    val path: String,
)

object __Codec_AlreadyExists_ : salvo.WireCodec<AlreadyExists> {
    override fun enc(v: AlreadyExists, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.path, out)
    }
    override fun dec(inp: salvo.WireIn): AlreadyExists = AlreadyExists(salvo.StrCodec.dec(inp))
}

data class NotADirectory(
    val path: String,
)

object __Codec_NotADirectory_ : salvo.WireCodec<NotADirectory> {
    override fun enc(v: NotADirectory, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.path, out)
    }
    override fun dec(inp: salvo.WireIn): NotADirectory = NotADirectory(salvo.StrCodec.dec(inp))
}

data class PathEscapes(
    val path: String,
)

object __Codec_PathEscapes_ : salvo.WireCodec<PathEscapes> {
    override fun enc(v: PathEscapes, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.path, out)
    }
    override fun dec(inp: salvo.WireIn): PathEscapes = PathEscapes(salvo.StrCodec.dec(inp))
}

data class IoError(
    val path: String,
    val message: String,
)

object __Codec_IoError_ : salvo.WireCodec<IoError> {
    override fun enc(v: IoError, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.path, out)
        salvo.StrCodec.enc(v.message, out)
    }
    override fun dec(inp: salvo.WireIn): IoError = IoError(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class Streaming(
    val error: salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>,
)

object __Codec_Streaming_ : salvo.WireCodec<Streaming> {
    override fun enc(v: Streaming, out: salvo.WireOut) {
        salvo.Union2Codec(salvo.std.stream.__Codec_InvalidUtf8_, salvo.std.stream.__Codec_StreamFailed_).enc(v.error, out)
    }
    override fun dec(inp: salvo.WireIn): Streaming = Streaming(salvo.Union2Codec(salvo.std.stream.__Codec_InvalidUtf8_, salvo.std.stream.__Codec_StreamFailed_).dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun toStr(kind: salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>): String {
    return when {
        (kind is salvo.Union7.U1<*, *, *, *, *, *, *>) -> {
            val kind__1_: NotFound = ((kind as salvo.Union7.U1<*, *, *, *, *, *, *>).value as NotFound)
            return "no such file or directory: ${kind__1_.path}"
        }
        (kind is salvo.Union7.U2<*, *, *, *, *, *, *>) -> {
            val kind__2_: PermissionDenied = ((kind as salvo.Union7.U2<*, *, *, *, *, *, *>).value as PermissionDenied)
            return "permission denied: ${kind__2_.path}"
        }
        (kind is salvo.Union7.U3<*, *, *, *, *, *, *>) -> {
            val kind__3_: AlreadyExists = ((kind as salvo.Union7.U3<*, *, *, *, *, *, *>).value as AlreadyExists)
            return "already exists: ${kind__3_.path}"
        }
        (kind is salvo.Union7.U4<*, *, *, *, *, *, *>) -> {
            val kind__4_: NotADirectory = ((kind as salvo.Union7.U4<*, *, *, *, *, *, *>).value as NotADirectory)
            return "not a directory: ${kind__4_.path}"
        }
        (kind is salvo.Union7.U5<*, *, *, *, *, *, *>) -> {
            val kind__5_: PathEscapes = ((kind as salvo.Union7.U5<*, *, *, *, *, *, *>).value as PathEscapes)
            return "path escapes the root: ${kind__5_.path}"
        }
        (kind is salvo.Union7.U6<*, *, *, *, *, *, *>) -> {
            val kind__6_: IoError = ((kind as salvo.Union7.U6<*, *, *, *, *, *, *>).value as IoError)
            return "io error: ${kind__6_.path}: ${kind__6_.message}"
        }
        (kind is salvo.Union7.U7<*, *, *, *, *, *, *>) -> {
            val kind__7_: Streaming = ((kind as salvo.Union7.U7<*, *, *, *, *, *, *>).value as Streaming)
            return salvo.std.stream.toStr(kind__7_.error)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs:205:5"))
        }
    }
}

fun fsStreamError(e: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>): salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> {
    return salvo.std.core.checked.checked(salvo.Union7.U7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>(Streaming(error = salvo.std.core.checked.detach(e))))
}

data class FileInfo(
    val size: Long,
    val isDir: Boolean,
)

object __Codec_FileInfo_ : salvo.WireCodec<FileInfo> {
    override fun enc(v: FileInfo, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.size, out)
        salvo.BoolCodec.enc(v.isDir, out)
    }
    override fun dec(inp: salvo.WireIn): FileInfo = FileInfo(salvo.LongCodec.dec(inp), salvo.BoolCodec.dec(inp))
}

interface Fs {
    fun openRead(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun openWrite(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun openAppend(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun exists(path: salvo.std.fs.path.Path): Boolean
    fun metadata(path: salvo.std.fs.path.Path): salvo.Union2<FileInfo, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun listDir(path: salvo.std.fs.path.Path): salvo.Union2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun createDirs(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun delete(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
    fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>
}

class __Mon_Fs_(
    private val inner: Fs,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Fs {
    override fun openRead(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openRead(path) } finally { lock.unlock() }
    }
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openReadAt(path, offset) } finally { lock.unlock() }
    }
    override fun openWrite(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openWrite(path) } finally { lock.unlock() }
    }
    override fun openAppend(path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openAppend(path) } finally { lock.unlock() }
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.exists(path) } finally { lock.unlock() }
    }
    override fun metadata(path: salvo.std.fs.path.Path): salvo.Union2<FileInfo, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.metadata(path) } finally { lock.unlock() }
    }
    override fun listDir(path: salvo.std.fs.path.Path): salvo.Union2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.listDir(path) } finally { lock.unlock() }
    }
    override fun createDirs(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.createDirs(path) } finally { lock.unlock() }
    }
    override fun delete(path: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.delete(path) } finally { lock.unlock() }
    }
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.renamePath(from, to) } finally { lock.unlock() }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun openLines(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.Union2<salvo.std.stream.Lines, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openRead(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<salvo.std.stream.Lines, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.InStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.InStream)
    return salvo.Union2.U1<salvo.std.stream.Lines, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.lines(opened__2_)))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun openChunks(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path, size: Int): salvo.Union2<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openRead(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.InStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.InStream)
    return salvo.Union2.U1<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.chunks(opened__2_, size)))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readToStr(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openRead(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<String, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.InStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.InStream)
    val s: salvo.std.stream.InStream = opened__2_
    val content: salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.readAll(s)
    if ((content is salvo.Union2.U2<*, *>)) {
        val content__3_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((content as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__InStream_(s)
        if ((closed is salvo.Union2.U2<*, *>)) {
            val closed__4_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(closed__4_)
        }
        return salvo.Union2.U2<String, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(content__3_)))
    }
    val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__InStream_(s)
    if ((closed is salvo.Union2.U2<*, *>)) {
        val closed__5_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        return salvo.Union2.U2<String, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(closed__5_)))
    }
    val content__6_: String = ((content as salvo.Union2.U1<*, *>).value as String)
    return salvo.Union2.U1<String, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(content__6_))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readLines(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.Union2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openRead(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.InStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.InStream)
    val p: salvo.std.stream.Lines = salvo.std.stream.lines(opened__2_)
    val out: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    while (true) {
        val __step__4_: salvo.Union2<String, salvo.std.core.iterator.Finished> = salvo.std.stream.next__Lines_(streams_, p)
        when {
            (__step__4_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__5_: String = ((__step__4_ as salvo.Union2.U1<*, *>).value as String)
                val line: String = __emitted__5_
                salvo.std.core.list.addPlatform_(out, line)
            }
            else -> {
                break
            }
        }
    }
    val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = salvo.std.stream.close__Lines_(streams_, p)
    if ((closed is salvo.Union2.U2<*, *>)) {
        val closed__6_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        return salvo.Union2.U2<List<String>, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(closed__6_)))
    }
    val done: List<String> = out
    return salvo.Union2.U1<List<String>, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(done))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun writeStr(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path, content: String): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openWrite(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.OutStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.OutStream)
    val s: salvo.std.stream.OutStream = opened__2_
    val written: Long = streams_.write(s, content)
    val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__OutStream_(s)
    if ((closed is salvo.Union2.U2<*, *>)) {
        val closed__3_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(closed__3_)))
    }
    return salvo.Union2.U1<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(written))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readToBytes(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openRead(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.InStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.InStream)
    val s: salvo.std.stream.InStream = opened__2_
    val buf: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
    val filling: salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = salvo.std.stream.fillFrom(streams_, s, buf)
    if ((filling is salvo.Union2.U2<*, *>)) {
        val filling__3_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((filling as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__InStream_(s)
        if ((closed is salvo.Union2.U2<*, *>)) {
            val closed__4_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(closed__4_)
        }
        return salvo.Union2.U2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(filling__3_)))
    }
    val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__InStream_(s)
    if ((closed is salvo.Union2.U2<*, *>)) {
        val closed__5_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        return salvo.Union2.U2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(closed__5_)))
    }
    val done: salvo.platform.std.core.bytes.Bytes = buf
    return salvo.Union2.U1<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(done))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun writeBytesTo(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path, data: salvo.platform.std.core.bytes.Bytes): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openWrite(path)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.OutStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.OutStream)
    val s: salvo.std.stream.OutStream = opened__2_
    val written: Long = streams_.writeBytes(s, data)
    val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__OutStream_(s)
    if ((closed is salvo.Union2.U2<*, *>)) {
        val closed__3_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(closed__3_)))
    }
    return salvo.Union2.U1<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(written))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun copyFile(fs_: Fs, streams_: salvo.std.stream.Streams, from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> {
    val opened: salvo.Union2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openRead(from)
    if ((opened is salvo.Union2.U2<*, *>)) {
        val opened__1_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((opened as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(opened__1_)
    }
    val opened__2_: salvo.std.stream.InStream = ((opened as salvo.Union2.U1<*, *>).value as salvo.std.stream.InStream)
    val s: salvo.std.stream.InStream = opened__2_
    val created: salvo.Union2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>> = fs_.openWrite(to)
    if ((created is salvo.Union2.U2<*, *>)) {
        val created__3_: salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>> = ((created as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>)
        val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__InStream_(s)
        if ((closed is salvo.Union2.U2<*, *>)) {
            val closed__4_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(closed__4_)
        }
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(created__3_)
    }
    val created__5_: salvo.std.stream.OutStream = ((created as salvo.Union2.U1<*, *>).value as salvo.std.stream.OutStream)
    val w: salvo.std.stream.OutStream = created__5_
    val moved: salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = salvo.std.stream.copyStream(streams_, s, w)
    val shutW: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__OutStream_(w)
    val shutS: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>> = streams_.close__InStream_(s)
    if ((moved is salvo.Union2.U2<*, *>)) {
        val moved__6_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((moved as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        if ((shutW is salvo.Union2.U2<*, *>)) {
            val shutW__7_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((shutW as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(shutW__7_)
        }
        if ((shutS is salvo.Union2.U2<*, *>)) {
            val shutS__8_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((shutS as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(shutS__8_)
        }
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(moved__6_)))
    }
    if ((shutW is salvo.Union2.U2<*, *>)) {
        val shutW__9_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((shutW as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        if ((shutS is salvo.Union2.U2<*, *>)) {
            val shutS__10_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((shutS as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
            salvo.std.core.checked.ignore(shutS__10_)
        }
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(shutW__9_)))
    }
    if ((shutS is salvo.Union2.U2<*, *>)) {
        val shutS__11_: salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>> = ((shutS as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<salvo.std.stream.InvalidUtf8, salvo.std.stream.StreamFailed>>)
        return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.err(salvo.std.fs.fsStreamError(shutS__11_)))
    }
    val moved__12_: Long = ((moved as salvo.Union2.U1<*, *>).value as Long)
    return salvo.Union2.U1<Long, salvo.std.core.checked.Checked<salvo.Union7<NotFound, PermissionDenied, AlreadyExists, NotADirectory, PathEscapes, IoError, Streaming>>>(salvo.std.core.result.ok(moved__12_))
}

