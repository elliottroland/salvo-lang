package salvo.std.fs


sealed interface FsError {
    val value: Any?
    data class NotFound(override val value: salvo.std.fs.NotFound) : FsError
    data class PermissionDenied(override val value: salvo.std.fs.PermissionDenied) : FsError
    data class AlreadyExists(override val value: salvo.std.fs.AlreadyExists) : FsError
    data class NotADirectory(override val value: salvo.std.fs.NotADirectory) : FsError
    data class PathEscapes(override val value: salvo.std.fs.PathEscapes) : FsError
    data class IoError(override val value: salvo.std.fs.IoError) : FsError
    data class Streaming(override val value: salvo.std.fs.Streaming) : FsError
}

// Factories for the host: one per arm of the union [platform-factory].
object FsErrors {
    fun notFound(value: NotFound): FsError = FsError.NotFound(value)
    fun permissionDenied(value: PermissionDenied): FsError = FsError.PermissionDenied(value)
    fun alreadyExists(value: AlreadyExists): FsError = FsError.AlreadyExists(value)
    fun notADirectory(value: NotADirectory): FsError = FsError.NotADirectory(value)
    fun pathEscapes(value: PathEscapes): FsError = FsError.PathEscapes(value)
    fun ioError(value: IoError): FsError = FsError.IoError(value)
    fun streaming(value: Streaming): FsError = FsError.Streaming(value)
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
    val error: salvo.std.stream.StreamError,
)

object __Codec_Streaming_ : salvo.WireCodec<Streaming> {
    override fun enc(v: Streaming, out: salvo.WireOut) {
        salvo.unions.salvo_std_stream_StreamErrorCodec().enc(v.error, out)
    }
    override fun dec(inp: salvo.WireIn): Streaming = Streaming(salvo.unions.salvo_std_stream_StreamErrorCodec().dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun toStr(kind: FsError): String {
    return when {
        (kind is FsError.NotFound) -> {
            val kindNotfound: NotFound = ((kind as FsError.NotFound).value as NotFound)
            return "no such file or directory: ${kindNotfound.path}"
        }
        (kind is FsError.PermissionDenied) -> {
            val kindPermissiondenied: PermissionDenied = ((kind as FsError.PermissionDenied).value as PermissionDenied)
            return "permission denied: ${kindPermissiondenied.path}"
        }
        (kind is FsError.AlreadyExists) -> {
            val kindAlreadyexists: AlreadyExists = ((kind as FsError.AlreadyExists).value as AlreadyExists)
            return "already exists: ${kindAlreadyexists.path}"
        }
        (kind is FsError.NotADirectory) -> {
            val kindNotadirectory: NotADirectory = ((kind as FsError.NotADirectory).value as NotADirectory)
            return "not a directory: ${kindNotadirectory.path}"
        }
        (kind is FsError.PathEscapes) -> {
            val kindPathescapes: PathEscapes = ((kind as FsError.PathEscapes).value as PathEscapes)
            return "path escapes the root: ${kindPathescapes.path}"
        }
        (kind is FsError.IoError) -> {
            val kindIoerror: IoError = ((kind as FsError.IoError).value as IoError)
            return "io error: ${kindIoerror.path}: ${kindIoerror.message}"
        }
        (kind is FsError.Streaming) -> {
            val kindStreaming: Streaming = ((kind as FsError.Streaming).value as Streaming)
            return salvo.std.stream.toStr(kindStreaming.error)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:205:5"))
        }
    }
}

fun fsStreamError(e: salvo.std.core.checked.Checked<salvo.std.stream.StreamError>): salvo.std.core.checked.Checked<FsError> {
    return salvo.std.core.checked.checked(FsError.Streaming(Streaming(error = salvo.std.core.checked.detach(e))))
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
    fun openRead(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>>
    fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>>
    fun openWrite(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<FsError>>
    fun openAppend(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<FsError>>
    fun exists(path: salvo.std.fs.path.Path): Boolean
    fun metadata(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<FileInfo, salvo.std.core.checked.Checked<FsError>>
    fun listDir(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<FsError>>
    fun createDirs(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<FsError>>
    fun delete(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<FsError>>
    fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<FsError>>
}

class __Mon_Fs_(
    private val inner: Fs,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Fs {
    override fun openRead(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openRead(path) } finally { lock.unlock() }
    }
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openReadAt(path, offset) } finally { lock.unlock() }
    }
    override fun openWrite(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openWrite(path) } finally { lock.unlock() }
    }
    override fun openAppend(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.openAppend(path) } finally { lock.unlock() }
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.exists(path) } finally { lock.unlock() }
    }
    override fun metadata(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<FileInfo, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.metadata(path) } finally { lock.unlock() }
    }
    override fun listDir(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.listDir(path) } finally { lock.unlock() }
    }
    override fun createDirs(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.createDirs(path) } finally { lock.unlock() }
    }
    override fun delete(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.delete(path) } finally { lock.unlock() }
    }
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<FsError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.renamePath(from, to) } finally { lock.unlock() }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun openLines(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.Lines, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> = fs_.openRead(path)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.Lines, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<salvo.std.stream.Lines, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.Lines, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:349:13\u001Fstd/fs/open_lines")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.Lines, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.Lines, salvo.std.core.checked.Checked<FsError>>(salvo.std.stream.lines(openedOk)), "returned\u001Fstd/fs:352:13\u001Fstd/fs/open_lines")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:347:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun openChunks(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path, size: Int): salvo.std.core.result.Result<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> = fs_.openRead(path)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:394:13\u001Fstd/fs/open_chunks")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk2: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.Chunks, salvo.std.core.checked.Checked<FsError>>(salvo.std.stream.chunks(openedOk2, size)), "returned\u001Fstd/fs:397:13\u001Fstd/fs/open_chunks")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:392:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readToStr(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> = fs_.openRead(path)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<String, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:431:13\u001Fstd/fs/read_to_str")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk3: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val s: salvo.std.stream.InStream = openedOk3
            val content: salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.readAll(s)
            when {
                (content is salvo.std.core.result.Result.Err<*, *>) -> {
                    val contentErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((content as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                    val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.inClose(s)
                    if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                        val closedErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                        salvo.std.core.checked.ignore(closedErr)
                    }
                    return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<String, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(contentErr)), "returned\u001Fstd/fs:444:21\u001Fstd/fs/read_to_str")
                }
                (content is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val contentOk: String = ((content as salvo.std.core.result.Result.Ok<*, *>).value as String)
                    val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.inClose(s)
                    if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                        val closedErr2: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                        return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<String, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(closedErr2)), "returned\u001Fstd/fs:449:25\u001Fstd/fs/read_to_str")
                    }
                    return salvo.returnedAt<salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<String, salvo.std.core.checked.Checked<FsError>>(contentOk), "returned\u001Fstd/fs:451:21\u001Fstd/fs/read_to_str")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:436:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:429:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readLines(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> = fs_.openRead(path)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<List<String>, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:484:13\u001Fstd/fs/read_lines")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk4: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val p: salvo.std.stream.Lines = salvo.std.stream.lines(openedOk4)
            val out: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
            while (true) {
                val __step__3_: String? = salvo.std.stream.Lines_next(streams_, p)
                when {
                    (__step__3_ != null) -> {
                        val __emitted__4_: String = __step__3_!!
                        val line: String = __emitted__4_
                        salvo.std.core.list.addPlatform_(out, line)
                    }
                    else -> {
                        break
                    }
                }
            }
            val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.stream.Lines_close(streams_, p)
            if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                val closedErr3: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<List<String>, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(closedErr3)), "returned\u001Fstd/fs:494:17\u001Fstd/fs/read_lines")
            }
            val done: List<String> = out
            return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<List<String>, salvo.std.core.checked.Checked<FsError>>(done), "returned\u001Fstd/fs:497:13\u001Fstd/fs/read_lines")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:482:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun writeStr(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path, content: String): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<FsError>> = fs_.openWrite(path)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:524:13\u001Fstd/fs/write_str")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk5: salvo.std.stream.OutStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.OutStream)
            val s: salvo.std.stream.OutStream = openedOk5
            val written: Long = streams_.write(s, content)
            val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.outClose(s)
            if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                val closedErr4: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(closedErr4)), "returned\u001Fstd/fs:531:17\u001Fstd/fs/write_str")
            }
            return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<FsError>>(written), "returned\u001Fstd/fs:533:13\u001Fstd/fs/write_str")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:522:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readToBytes(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> = fs_.openRead(path)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:560:13\u001Fstd/fs/read_to_bytes")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk6: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val s: salvo.std.stream.InStream = openedOk6
            val buf: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
            val filling: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.stream.fillFrom(streams_, s, buf)
            if ((filling is salvo.std.core.result.Result.Err<*, *>)) {
                val fillingErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((filling as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.inClose(s)
                if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                    val closedErr5: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                    salvo.std.core.checked.ignore(closedErr5)
                }
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(fillingErr)), "returned\u001Fstd/fs:571:17\u001Fstd/fs/read_to_bytes")
            }
            val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.inClose(s)
            if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                val closedErr6: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(closedErr6)), "returned\u001Fstd/fs:575:17\u001Fstd/fs/read_to_bytes")
            }
            val done: salvo.platform.std.core.bytes.Bytes = buf
            return salvo.returnedAt<salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<FsError>>(done), "returned\u001Fstd/fs:578:13\u001Fstd/fs/read_to_bytes")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:558:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun writeBytesTo(fs_: Fs, streams_: salvo.std.stream.Streams, path: salvo.std.fs.path.Path, data: salvo.platform.std.core.bytes.Bytes): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<FsError>> = fs_.openWrite(path)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:602:13\u001Fstd/fs/write_bytes_to")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk7: salvo.std.stream.OutStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.OutStream)
            val s: salvo.std.stream.OutStream = openedOk7
            val written: Long = streams_.writeBytes(s, data)
            val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.outClose(s)
            if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                val closedErr7: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(closedErr7)), "returned\u001Fstd/fs:609:17\u001Fstd/fs/write_bytes_to")
            }
            return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<FsError>>(written), "returned\u001Fstd/fs:611:13\u001Fstd/fs/write_bytes_to")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:600:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun copyFile(fs_: Fs, streams_: salvo.std.stream.Streams, from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>> {
    val opened: salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<FsError>> = fs_.openRead(from)
    return when {
        (opened is salvo.std.core.result.Result.Err<*, *>) -> {
            val __trace3_: salvo.Trace? = salvo.traceOf(opened)
            val opened__1_: salvo.std.core.checked.Checked<FsError> = ((opened as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
            return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(opened__1_), __trace3_), "returned\u001Fstd/fs:643:13\u001Fstd/fs/copy_file")
        }
        (opened is salvo.std.core.result.Result.Ok<*, *>) -> {
            val openedOk8: salvo.std.stream.InStream = ((opened as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.InStream)
            val s: salvo.std.stream.InStream = openedOk8
            val created: salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<FsError>> = fs_.openWrite(to)
            when {
                (created is salvo.std.core.result.Result.Err<*, *>) -> {
                    val __trace8_: salvo.Trace? = salvo.traceOf(created)
                    val created__2_: salvo.std.core.checked.Checked<FsError> = ((created as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<FsError>)
                    val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.inClose(s)
                    if ((closed is salvo.std.core.result.Result.Err<*, *>)) {
                        val closedErr8: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                        salvo.std.core.checked.ignore(closedErr8)
                    }
                    return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(created__2_), __trace8_), "returned\u001Fstd/fs:654:21\u001Fstd/fs/copy_file")
                }
                (created is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val createdOk: salvo.std.stream.OutStream = ((created as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.stream.OutStream)
                    val w: salvo.std.stream.OutStream = createdOk
                    val moved: salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = salvo.std.stream.copyStream(streams_, s, w)
                    val shutW: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.outClose(w)
                    val shutS: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> = streams_.inClose(s)
                    when {
                        (moved is salvo.std.core.result.Result.Err<*, *>) -> {
                            val movedErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((moved as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                            if ((shutW is salvo.std.core.result.Result.Err<*, *>)) {
                                val shutWErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((shutW as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                                salvo.std.core.checked.ignore(shutWErr)
                            }
                            if ((shutS is salvo.std.core.result.Result.Err<*, *>)) {
                                val shutSErr: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((shutS as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                                salvo.std.core.checked.ignore(shutSErr)
                            }
                            return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(movedErr)), "returned\u001Fstd/fs:672:29\u001Fstd/fs/copy_file")
                        }
                        (moved is salvo.std.core.result.Result.Ok<*, *>) -> {
                            val movedOk: Long = ((moved as salvo.std.core.result.Result.Ok<*, *>).value as Long)
                            if ((shutW is salvo.std.core.result.Result.Err<*, *>)) {
                                val shutWErr2: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((shutW as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                                if ((shutS is salvo.std.core.result.Result.Err<*, *>)) {
                                    val shutSErr2: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((shutS as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                                    salvo.std.core.checked.ignore(shutSErr2)
                                }
                                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(shutWErr2)), "returned\u001Fstd/fs:679:33\u001Fstd/fs/copy_file")
                            }
                            if ((shutS is salvo.std.core.result.Result.Err<*, *>)) {
                                val shutSErr3: salvo.std.core.checked.Checked<salvo.std.stream.StreamError> = ((shutS as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<salvo.std.stream.StreamError>)
                                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<FsError>>(salvo.std.fs.fsStreamError(shutSErr3)), "returned\u001Fstd/fs:682:33\u001Fstd/fs/copy_file")
                            }
                            return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<FsError>>>(salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<FsError>>(movedOk), "returned\u001Fstd/fs:684:29\u001Fstd/fs/copy_file")
                        }
                        else -> {
                            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:664:21"))
                        }
                    }
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:648:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs:641:5"))
        }
    }
}

