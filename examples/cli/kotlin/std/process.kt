package salvo.std.process

import salvo.*

interface Process {
    fun exit(code: Int): Nothing
}

class __Mon_Process_(
    private val inner: Process,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Process {
    override fun exit(code: Int): Nothing {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.exit(code) } finally { lock.unlock() }
    }
}

interface ProcessPlatform {
    fun exit(code: Int): Nothing
}

open class __Platform_Process_(private val impl: ProcessPlatform) : Process {
    override fun exit(code: Int): Nothing = impl.exit(code)
}


class __Platform_HostProcess_() : __Platform_Process_(salvo.platform.std.process.HostProcess())

