package salvo.std.fs.host

interface RawFs {
    fun rawOpenRead(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawOpenReadAt(path: String, offset: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawOpenWrite(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawOpenAppend(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawExists(path: String): Boolean
    fun rawMetadata(path: String): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.fs.FsError>
    fun rawListDir(path: String): salvo.std.core.result.Result<List<String>, salvo.std.fs.FsError>
    fun rawCreateDirs(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError>
    fun rawDelete(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError>
    fun rawRenamePath(from: String, to: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError>
}

class __Mon_RawFs_(
    private val inner: RawFs,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : RawFs {
    override fun rawOpenRead(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenRead(path) } finally { lock.unlock() }
    }
    override fun rawOpenReadAt(path: String, offset: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenReadAt(path, offset) } finally { lock.unlock() }
    }
    override fun rawOpenWrite(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenWrite(path) } finally { lock.unlock() }
    }
    override fun rawOpenAppend(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenAppend(path) } finally { lock.unlock() }
    }
    override fun rawExists(path: String): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawExists(path) } finally { lock.unlock() }
    }
    override fun rawMetadata(path: String): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawMetadata(path) } finally { lock.unlock() }
    }
    override fun rawListDir(path: String): salvo.std.core.result.Result<List<String>, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawListDir(path) } finally { lock.unlock() }
    }
    override fun rawCreateDirs(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawCreateDirs(path) } finally { lock.unlock() }
    }
    override fun rawDelete(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawDelete(path) } finally { lock.unlock() }
    }
    override fun rawRenamePath(from: String, to: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawRenamePath(from, to) } finally { lock.unlock() }
    }
}

interface RawFsPlatform {
    fun rawOpenRead(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawOpenReadAt(path: String, offset: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawOpenWrite(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawOpenAppend(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError>
    fun rawExists(path: String): Boolean
    fun rawMetadata(path: String): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.fs.FsError>
    fun rawListDir(path: String): salvo.std.core.result.Result<List<String>, salvo.std.fs.FsError>
    fun rawCreateDirs(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError>
    fun rawDelete(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError>
    fun rawRenamePath(from: String, to: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError>
}

open class __Platform_RawFs_(private val impl: RawFsPlatform) : RawFs {
    override fun rawOpenRead(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = impl.rawOpenRead(path)
    override fun rawOpenReadAt(path: String, offset: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = impl.rawOpenReadAt(path, offset)
    override fun rawOpenWrite(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = impl.rawOpenWrite(path)
    override fun rawOpenAppend(path: String): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = impl.rawOpenAppend(path)
    override fun rawExists(path: String): Boolean = impl.rawExists(path)
    override fun rawMetadata(path: String): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.fs.FsError> = impl.rawMetadata(path)
    override fun rawListDir(path: String): salvo.std.core.result.Result<List<String>, salvo.std.fs.FsError> = impl.rawListDir(path)
    override fun rawCreateDirs(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = impl.rawCreateDirs(path)
    override fun rawDelete(path: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = impl.rawDelete(path)
    override fun rawRenamePath(from: String, to: String): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = impl.rawRenamePath(from, to)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenRead {
    fun ok(value: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<Long, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<Long, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenReadAt {
    fun ok(value: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<Long, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<Long, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenWrite {
    fun ok(value: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<Long, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<Long, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenAppend {
    fun ok(value: Long): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<Long, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<Long, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawMetadata {
    fun ok(value: salvo.std.fs.FileInfo): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<salvo.std.fs.FileInfo, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<salvo.std.fs.FileInfo, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawListDir {
    fun ok(value: List<String>): salvo.std.core.result.Result<List<String>, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<List<String>, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<List<String>, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<List<String>, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawCreateDirs {
    fun ok(value: Unit): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<Unit, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<Unit, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawDelete {
    fun ok(value: Unit): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<Unit, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<Unit, salvo.std.fs.FsError>(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawRenamePath {
    fun ok(value: Unit): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = salvo.std.core.result.Result.Ok<Unit, salvo.std.fs.FsError>(value)
    fun err(value: salvo.std.fs.FsError): salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = salvo.std.core.result.Result.Err<Unit, salvo.std.fs.FsError>(value)
}


class __Platform_HostRawFs_() : __Platform_RawFs_(salvo.platform.std.fs.host.HostRawFs())

class DefaultFs(private val __dep0_: RawFs, private val __dep1_: salvo.std.stream.Streams) : salvo.std.fs.Fs {
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openRead(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = __dep0_.rawOpenRead(pathText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val rOk: Long = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Long)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.InStream(handle = rOk)), "returned\u001Fstd/fs/host:107:17\u001Fstd/fs/host/DefaultFs.open_read")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr)), "returned\u001Fstd/fs/host:110:17\u001Fstd/fs/host/DefaultFs.open_read")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:105:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = __dep0_.rawOpenReadAt(pathText, offset)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val rOk2: Long = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Long)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.InStream(handle = rOk2)), "returned\u001Fstd/fs/host:120:17\u001Fstd/fs/host/DefaultFs.open_read_at")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr2: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.InStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr2)), "returned\u001Fstd/fs/host:123:17\u001Fstd/fs/host/DefaultFs.open_read_at")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:118:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openWrite(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = __dep0_.rawOpenWrite(pathText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val rOk3: Long = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Long)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.OutStream(handle = rOk3)), "returned\u001Fstd/fs/host:133:17\u001Fstd/fs/host/DefaultFs.open_write")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr3: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr3)), "returned\u001Fstd/fs/host:136:17\u001Fstd/fs/host/DefaultFs.open_write")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:131:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openAppend(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<Long, salvo.std.fs.FsError> = __dep0_.rawOpenAppend(pathText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val rOk4: Long = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Long)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.stream.OutStream(handle = rOk4)), "returned\u001Fstd/fs/host:146:17\u001Fstd/fs/host/DefaultFs.open_append")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr4: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr4)), "returned\u001Fstd/fs/host:149:17\u001Fstd/fs/host/DefaultFs.open_append")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:144:9"))
            }
        }
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        val pathText: String = salvo.std.fs.path.toStr(path)
        return __dep0_.rawExists(pathText)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun metadata(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.fs.FsError> = __dep0_.rawMetadata(pathText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val rOk5: salvo.std.fs.FileInfo = ((r as salvo.std.core.result.Result.Ok<*, *>).value as salvo.std.fs.FileInfo)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(rOk5), "returned\u001Fstd/fs/host:164:17\u001Fstd/fs/host/DefaultFs.metadata")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr5: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr5)), "returned\u001Fstd/fs/host:167:17\u001Fstd/fs/host/DefaultFs.metadata")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:162:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun listDir(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<List<String>, salvo.std.fs.FsError> = __dep0_.rawListDir(pathText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val rOk6: List<String> = ((r as salvo.std.core.result.Result.Ok<*, *>).value as List<String>)
                return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(rOk6), "returned\u001Fstd/fs/host:177:17\u001Fstd/fs/host/DefaultFs.list_dir")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr6: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<List<String>, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr6)), "returned\u001Fstd/fs/host:180:17\u001Fstd/fs/host/DefaultFs.list_dir")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:175:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun createDirs(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = __dep0_.rawCreateDirs(pathText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Unit = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(Unit), "returned\u001Fstd/fs/host:190:17\u001Fstd/fs/host/DefaultFs.create_dirs")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr7: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr7)), "returned\u001Fstd/fs/host:193:17\u001Fstd/fs/host/DefaultFs.create_dirs")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:188:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun delete(path: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = __dep0_.rawDelete(pathText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Unit = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(Unit), "returned\u001Fstd/fs/host:203:17\u001Fstd/fs/host/DefaultFs.delete")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr8: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr8)), "returned\u001Fstd/fs/host:206:17\u001Fstd/fs/host/DefaultFs.delete")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:201:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>> {
        val fromText: String = salvo.std.fs.path.toStr(from)
        val toText: String = salvo.std.fs.path.toStr(to)
        val r: salvo.std.core.result.Result<Unit, salvo.std.fs.FsError> = __dep0_.rawRenamePath(fromText, toText)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Unit = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(Unit), "returned\u001Fstd/fs/host:217:17\u001Fstd/fs/host/DefaultFs.rename_path")
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val rErr9: salvo.std.fs.FsError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.fs.FsError)
                return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>>(salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.fs.FsError>>(salvo.std.core.checked.checked(rErr9)), "returned\u001Fstd/fs/host:220:17\u001Fstd/fs/host/DefaultFs.rename_path")
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/fs/host:215:9"))
            }
        }
    }
}

