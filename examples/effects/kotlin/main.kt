package salvo.main

import salvo.*

interface Clock {
    fun now(): Int
}

class __Mon_Clock_(
    private val inner: Clock,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Clock {
    override fun now(): Int {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.now() } finally { lock.unlock() }
    }
}

class TickingClock : Clock {
    var tick: Int = 0
    override fun now(): Int {
        tick = (tick + 5)
        return tick
    }
}

fun stamp(clock_: Clock, console_: salvo.std.core.console.Console, label: String) {
    val t: Int = clock_.now()
    salvo.main.banner(console_, "${label} at t=${t}")
}

fun banner(console_: salvo.std.core.console.Console, text: String) {
    salvo.std.core.console.println__Str_(console_, "   ${text}")
}

interface Logger {
    fun log(message: String)
}

class __Mon_Logger_(
    private val inner: Logger,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Logger {
    override fun log(message: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.log(message) } finally { lock.unlock() }
    }
}

class PlainLogger(private val __dep0_: salvo.std.core.console.Console) : Logger {
    override fun log(message: String) {
        salvo.std.core.console.println__Str_(__dep0_, "   ${message}")
    }
}

class QuietLogger : Logger {
    override fun log(message: String) {
    }
}

class Stamped(private val __dep0_: Logger, private val __dep1_: Clock) : Logger {
    override fun log(message: String) {
        __dep0_.log("[t=${__dep1_.now()}] ${message}")
    }
}

class Numbered(private val __dep0_: Logger) : Logger {
    var seen: Int = 0
    override fun log(message: String) {
        seen = (seen + 1)
        __dep0_.log("#${seen} ${message}")
    }
}

fun work(logger_: Logger, step: String) {
    logger_.log(step)
}

fun interception(logger_: Logger, clock_: Clock) {
    salvo.main.work(logger_, "4. plain")
    val __use__1_: Stamped = Stamped(logger_, clock_)
    val __lock___use__1__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__2_: Logger = __Mon_Logger_(__use__1_, __lock___use__1__)
    salvo.main.work(__handle__2_, "4. stamped")
    val __use__3_: Numbered = Numbered(__handle__2_)
    val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__4_: Logger = __Mon_Logger_(__use__3_, __lock___use__3__)
    salvo.main.work(__handle__4_, "4. numbered, then stamped")
    salvo.main.work(__handle__4_, "4. and again")
}

fun scoping(logger_: Logger) {
    salvo.main.work(logger_, "5. before the block")
    kotlin.run {
        val __use__1_: QuietLogger = QuietLogger()
        val __lock___use__1__ = java.util.concurrent.locks.ReentrantLock()
        val __handle__2_: Logger = __Mon_Logger_(__use__1_, __lock___use__1__)
        salvo.main.work(__handle__2_, "5. this line is swallowed")
    }
    salvo.main.work(logger_, "5. after the block, logging again")
}

interface Audit {
    fun record(what: String)
}

class __Mon_Audit_(
    private val inner: Audit,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Audit {
    override fun record(what: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.record(what) } finally { lock.unlock() }
    }
}

interface Metrics {
    fun record(what: String)
}

class __Mon_Metrics_(
    private val inner: Metrics,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Metrics {
    override fun record(what: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.record(what) } finally { lock.unlock() }
    }
}

class ConsoleAudit(private val __dep0_: salvo.std.core.console.Console) : Audit {
    override fun record(what: String) {
        salvo.std.core.console.println__Str_(__dep0_, "   audit: ${what}")
    }
}

class ConsoleMetrics(private val __dep0_: salvo.std.core.console.Console) : Metrics {
    override fun record(what: String) {
        salvo.std.core.console.println__Str_(__dep0_, "   metric: ${what}")
    }
}

fun auditOnly(audit_: Audit, what: String) {
    audit_.record(what)
}

fun auditAndMeasure(audit_: Audit, metrics_: Metrics, what: String) {
    audit_.record(what)
    metrics_.record(what)
}

interface Setting<T> {
    fun setting(copy: (T) -> T): T
}

class __Mon_Setting_<T>(
    private val inner: Setting<T>,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Setting<T> {
    override fun setting(copy: (T) -> T): T {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.setting(copy) } finally { lock.unlock() }
    }
}

class Fixed<T>(private val value: T) : Setting<T> {
    override fun setting(copy: (T) -> T): T {
        return copy(value)
    }
}

fun settings(setting_: Setting<Int>, setting_1_: Setting<String>, console_: salvo.std.core.console.Console) {
    val retries: Int = setting_.setting({ __a0_ -> __a0_ })
    val region: String = setting_1_.setting({ __a0_ -> __a0_ })
    salvo.std.core.console.println__Str_(console_, "   retries=${retries} region=${region}")
}

fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val __use__3_: TickingClock = TickingClock()
    val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__4_: Clock = __Mon_Clock_(__use__3_, __lock___use__3__)
    salvo.std.core.console.println__Str_(__handle__2_, "1. the clock reads ${__handle__4_.now()}, then ${__handle__4_.now()}")
    salvo.std.core.console.println__Str_(__handle__2_, "2. two effects in one signature:")
    salvo.main.stamp(__handle__4_, __handle__2_, "2. a labelled moment")
    salvo.std.core.console.println__Str_(__handle__2_, "3. a logger whose handler needs the console:")
    val __use__5_: PlainLogger = PlainLogger(__handle__2_)
    val __lock___use__5__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__6_: Logger = __Mon_Logger_(__use__5_, __lock___use__5__)
    salvo.main.work(__handle__6_, "3. logged through the console")
    salvo.std.core.console.println__Str_(__handle__2_, "4. interception — each `use` wraps the one before it:")
    salvo.main.interception(__handle__6_, __handle__4_)
    salvo.std.core.console.println__Str_(__handle__2_, "5. shadowing is not wrapping:")
    salvo.main.scoping(__handle__6_)
    salvo.std.core.console.println__Str_(__handle__2_, "6. two effects, one member name:")
    val __use__7_: ConsoleAudit = ConsoleAudit(__handle__2_)
    val __lock___use__7__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__8_: Audit = __Mon_Audit_(__use__7_, __lock___use__7__)
    salvo.main.auditOnly(__handle__8_, "6. audited only")
    val __use__9_: ConsoleMetrics = ConsoleMetrics(__handle__2_)
    val __lock___use__9__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__10_: Metrics = __Mon_Metrics_(__use__9_, __lock___use__9__)
    salvo.main.auditAndMeasure(__handle__8_, __handle__10_, "6. audited and measured")
    salvo.std.core.console.println__Str_(__handle__2_, "7. two instances of one generic effect:")
    val __use__11_: Fixed<Int> = Fixed<Int>(value = 3)
    val __lock___use__11__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__12_: Setting<Int> = __Mon_Setting_<Int>(__use__11_, __lock___use__11__)
    val __use__13_: Fixed<String> = Fixed<String>(value = "eu-west-1")
    val __lock___use__13__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__14_: Setting<String> = __Mon_Setting_<String>(__use__13_, __lock___use__13__)
    salvo.main.settings(__handle__12_, __handle__14_, __handle__2_)
}

