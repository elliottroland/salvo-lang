package salvo.std.fs.host

import salvo.*

interface RawFs {
    fun rawOpenRead(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawOpenReadAt(path: String, offset: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawOpenWrite(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawOpenAppend(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawExists(path: String): Boolean
    fun rawMetadata(path: String): Union2_<salvo.std.fs.FileInfo, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawListDir(path: String): Union2_<List<String>, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawCreateDirs(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawDelete(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawRenamePath(from: String, to: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
}

class __Mon_RawFs_(
    private val inner: RawFs,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : RawFs {
    override fun rawOpenRead(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenRead(path) } finally { lock.unlock() }
    }
    override fun rawOpenReadAt(path: String, offset: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenReadAt(path, offset) } finally { lock.unlock() }
    }
    override fun rawOpenWrite(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenWrite(path) } finally { lock.unlock() }
    }
    override fun rawOpenAppend(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawOpenAppend(path) } finally { lock.unlock() }
    }
    override fun rawExists(path: String): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawExists(path) } finally { lock.unlock() }
    }
    override fun rawMetadata(path: String): Union2_<salvo.std.fs.FileInfo, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawMetadata(path) } finally { lock.unlock() }
    }
    override fun rawListDir(path: String): Union2_<List<String>, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawListDir(path) } finally { lock.unlock() }
    }
    override fun rawCreateDirs(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawCreateDirs(path) } finally { lock.unlock() }
    }
    override fun rawDelete(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawDelete(path) } finally { lock.unlock() }
    }
    override fun rawRenamePath(from: String, to: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawRenamePath(from, to) } finally { lock.unlock() }
    }
}

interface RawFsPlatform {
    fun rawOpenRead(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawOpenReadAt(path: String, offset: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawOpenWrite(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawOpenAppend(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawExists(path: String): Boolean
    fun rawMetadata(path: String): Union2_<salvo.std.fs.FileInfo, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawListDir(path: String): Union2_<List<String>, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawCreateDirs(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawDelete(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
    fun rawRenamePath(from: String, to: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>
}

open class __Platform_RawFs_(private val impl: RawFsPlatform) : RawFs {
    override fun rawOpenRead(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawOpenRead(path)
    override fun rawOpenReadAt(path: String, offset: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawOpenReadAt(path, offset)
    override fun rawOpenWrite(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawOpenWrite(path)
    override fun rawOpenAppend(path: String): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawOpenAppend(path)
    override fun rawExists(path: String): Boolean = impl.rawExists(path)
    override fun rawMetadata(path: String): Union2_<salvo.std.fs.FileInfo, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawMetadata(path)
    override fun rawListDir(path: String): Union2_<List<String>, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawListDir(path)
    override fun rawCreateDirs(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawCreateDirs(path)
    override fun rawDelete(path: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawDelete(path)
    override fun rawRenamePath(from: String, to: String): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = impl.rawRenamePath(from, to)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenRead {
    fun ok(value: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenReadAt {
    fun ok(value: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenWrite {
    fun ok(value: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawOpenAppend {
    fun ok(value: Long): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawMetadata {
    fun ok(value: salvo.std.fs.FileInfo): Union2_<salvo.std.fs.FileInfo, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<salvo.std.fs.FileInfo, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawListDir {
    fun ok(value: List<String>): Union2_<List<String>, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<List<String>, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawCreateDirs {
    fun ok(value: Unit): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawDelete {
    fun ok(value: Unit): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}

// Factories for the host: one per arm of the union [platform-factory].
object RawRenamePath {
    fun ok(value: Unit): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U1(value)
    fun err(value: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>): Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = salvo.Union2_.U2(value)
}


class __Platform_HostRawFs_() : __Platform_RawFs_(salvo.platform.std.fs.host.HostRawFs())

class DefaultFs(private val __dep0_: RawFs, private val __dep1_: salvo.std.stream.Streams) : salvo.std.fs.Fs {
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openRead(path: salvo.std.fs.path.Path): Union2_<salvo.std.stream.InStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawOpenRead(pathText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: Long = ((r as Union2_.U1<*, *>).value as Long)
                return Union2_.U1<salvo.std.stream.InStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.InStream(handle = r__1_)))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:105:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openReadAt(path: salvo.std.fs.path.Path, offset: Long): Union2_<salvo.std.stream.InStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawOpenReadAt(pathText, offset)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: Long = ((r as Union2_.U1<*, *>).value as Long)
                return Union2_.U1<salvo.std.stream.InStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.InStream(handle = r__1_)))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<salvo.std.stream.InStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:118:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openWrite(path: salvo.std.fs.path.Path): Union2_<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawOpenWrite(pathText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: Long = ((r as Union2_.U1<*, *>).value as Long)
                return Union2_.U1<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.OutStream(handle = r__1_)))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:131:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun openAppend(path: salvo.std.fs.path.Path): Union2_<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<Long, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawOpenAppend(pathText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: Long = ((r as Union2_.U1<*, *>).value as Long)
                return Union2_.U1<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(salvo.std.stream.OutStream(handle = r__1_)))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<salvo.std.stream.OutStream, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:144:9"))
            }
        }
    }
    override fun exists(path: salvo.std.fs.path.Path): Boolean {
        val pathText: String = salvo.std.fs.path.toStr(path)
        return __dep0_.rawExists(pathText)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun metadata(path: salvo.std.fs.path.Path): Union2_<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<salvo.std.fs.FileInfo, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawMetadata(pathText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: salvo.std.fs.FileInfo = ((r as Union2_.U1<*, *>).value as salvo.std.fs.FileInfo)
                return Union2_.U1<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(r__1_))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<salvo.std.fs.FileInfo, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:162:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun listDir(path: salvo.std.fs.path.Path): Union2_<List<String>, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<List<String>, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawListDir(pathText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: List<String> = ((r as Union2_.U1<*, *>).value as List<String>)
                return Union2_.U1<List<String>, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(r__1_))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<List<String>, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:175:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun createDirs(path: salvo.std.fs.path.Path): Union2_<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawCreateDirs(pathText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: Unit = ((r as Union2_.U1<*, *>).value as Unit)
                return Union2_.U1<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(Unit))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:188:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun delete(path: salvo.std.fs.path.Path): Union2_<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val pathText: String = salvo.std.fs.path.toStr(path)
        val r: Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawDelete(pathText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: Unit = ((r as Union2_.U1<*, *>).value as Unit)
                return Union2_.U1<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(Unit))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:201:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun renamePath(from: salvo.std.fs.path.Path, to: salvo.std.fs.path.Path): Union2_<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>> {
        val fromText: String = salvo.std.fs.path.toStr(from)
        val toText: String = salvo.std.fs.path.toStr(to)
        val r: Union2_<Unit, Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>> = __dep0_.rawRenamePath(fromText, toText)
        return when {
            (r is Union2_.U1<*, *>) -> {
                val r__1_: Unit = ((r as Union2_.U1<*, *>).value as Unit)
                return Union2_.U1<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.ok(Unit))
            }
            (r is Union2_.U2<*, *>) -> {
                val r__2_: Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming> = ((r as Union2_.U2<*, *>).value as Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>)
                return Union2_.U2<Unit, salvo.std.core.checked.Checked<Union7_<salvo.std.fs.NotFound, salvo.std.fs.PermissionDenied, salvo.std.fs.AlreadyExists, salvo.std.fs.NotADirectory, salvo.std.fs.PathEscapes, salvo.std.fs.IoError, salvo.std.fs.Streaming>>>(salvo.std.core.result.err(salvo.std.core.checked.checked(r__2_)))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.fs.host:215:9"))
            }
        }
    }
}

