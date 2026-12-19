package salvo.std.core.console

interface Console {
    fun print(message: String)
    fun printerr(message: String)
    fun readln(): String?
}

class __Mon_Console_(
    private val inner: Console,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Console {
    override fun print(message: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.print(message) } finally { lock.unlock() }
    }
    override fun printerr(message: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.printerr(message) } finally { lock.unlock() }
    }
    override fun readln(): String? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readln() } finally { lock.unlock() }
    }
}

interface ConsolePlatform {
    fun print(message: String)
    fun printerr(message: String)
    fun readln(): String?
}

open class __Platform_Console_(private val impl: ConsolePlatform) : Console {
    override fun print(message: String) = impl.print(message)
    override fun printerr(message: String) = impl.printerr(message)
    override fun readln(): String? = impl.readln()
}


class __Platform_StdConsole_() : __Platform_Console_(salvo.platform.std.core.console.StdConsole())

fun Str_println(console_: Console, message: String) {
    console_.print(message)
    console_.print("\n")
}

fun<T> println(console_: Console, value: T, toStr: (T) -> String) {
    salvo.std.core.console.Str_println(console_, toStr(value))
}

