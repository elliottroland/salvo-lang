package salvo.std.runtime.timers

val __module_use0_: Deadlines by kotlin.lazy {
    val __module_use0_: Deadlines = Deadlines()
    __module_use0_
}

val __module_use0_0_: DeadlineTable by kotlin.lazy {
    val __lock___module_use0__ = java.util.concurrent.locks.ReentrantLock()
    val __module_use0_0_: DeadlineTable = __Mon_DeadlineTable_(__module_use0_, __lock___module_use0__)
    __module_use0_0_
}

val __module_use1_: Wheel by kotlin.lazy {
    val __module_use1_: Wheel = __Stub_Wheel_(kotlin.run { val __h_ = Wheeling(); val __a_ = salvo.SalvoSched.spawn(salvo.SalvoSched.thread(), __h_.__mailboxCapacity_, __Actor_Wheeling_(__h_), __Actor_Wheeling_.__DECODE_); __a_ })
    __module_use1_
}

interface DeadlineTable {
    fun register(at: Long, done: salvo.SalvoReply): Boolean
    fun wheelParker(p: salvo.platform.std.runtime.Parker)
    fun waker(): salvo.platform.std.runtime.Parker?
    fun takeDue(now: Long): salvo.platform.std.core.list.MutList<salvo.SalvoReply>
    fun nextDeadline(): Long?
    fun clear()
}

class __Mon_DeadlineTable_(
    private val inner: DeadlineTable,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : DeadlineTable {
    override fun register(at: Long, done: salvo.SalvoReply): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.register(at, done) } finally { lock.unlock() }
    }
    override fun wheelParker(p: salvo.platform.std.runtime.Parker) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.wheelParker(p) } finally { lock.unlock() }
    }
    override fun waker(): salvo.platform.std.runtime.Parker? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.waker() } finally { lock.unlock() }
    }
    override fun takeDue(now: Long): salvo.platform.std.core.list.MutList<salvo.SalvoReply> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.takeDue(now) } finally { lock.unlock() }
    }
    override fun nextDeadline(): Long? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.nextDeadline() } finally { lock.unlock() }
    }
    override fun clear() {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.clear() } finally { lock.unlock() }
    }
}

class Deadlines : DeadlineTable {
    var ats: salvo.platform.std.core.list.MutList<Long> = mutableListOf<Long>()
    var dones: salvo.platform.std.core.list.MutList<salvo.SalvoReply> = mutableListOf<salvo.SalvoReply>()
    var running: Boolean = false
    var parker: salvo.platform.std.runtime.Parker? = null
    var forgotten: salvo.platform.std.core.list.MutList<salvo.SalvoReply> = mutableListOf<salvo.SalvoReply>()
    override fun register(at: Long, done: salvo.SalvoReply): Boolean {
        salvo.std.core.list.addPlatform_(ats, at)
        salvo.std.core.list.addPlatform_(dones, done)
        if (running) {
            return false
        }
        running = true
        return true
    }
    override fun wheelParker(p: salvo.platform.std.runtime.Parker) {
        parker = p
    }
    override fun waker(): salvo.platform.std.runtime.Parker? {
        if (running) {
            return parker
        }
        return null
    }
    override fun takeDue(now: Long): salvo.platform.std.core.list.MutList<salvo.SalvoReply> {
        val due: salvo.platform.std.core.list.MutList<salvo.SalvoReply> = mutableListOf<salvo.SalvoReply>()
        var i: Int = 0
        while (true) {
            if (!((i < salvo.std.core.list.sizePlatform_(ats)))) {
                break
            }
            if ((kotlin.run {
                val __pick1_: Long? = salvo.std.core.list.List_get_platform_(ats, i)
                when {
                    (__pick1_ != null) -> {
                        val __kept1_: Long = __pick1_!!
                        __kept1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.timers:120:32")
                    }
                }
            } <= now)) {
                val _at: Long? = salvo.std.core.list.removeAtPlatform_(ats, i)
                val __subject__1_: salvo.SalvoReply? = salvo.std.core.list.removeAtPlatform_(dones, i)
                if ((__subject__1_ != null)) {
                    val r: salvo.SalvoReply = __subject__1_!!
                    salvo.std.core.list.addPlatform_(due, r)
                }
            } else {
                i = (i + 1)
            }
        }
        return due
    }
    override fun nextDeadline(): Long? {
        var earliest: Long? = null
        for (at in salvo.platform.std.core.list.each(ats)) {
            val earlier: Boolean = (if ((earliest != null)) {
                val e: Long = earliest!!
                (at < e)
            } else {
                true
            })
            if (earlier) {
                earliest = at
            }
        }
        if ((earliest == null)) {
            running = false
        }
        return earliest
    }
    override fun clear() {
        while (true) {
            val __subject__1_: salvo.SalvoReply? = salvo.std.core.list.removeFirstPlatform_(dones)
            if (!((__subject__1_ != null))) {
                break
            }
            val r: salvo.SalvoReply = __subject__1_!!
            salvo.std.core.list.addPlatform_(forgotten, r)
        }
        while (true) {
            if (!((salvo.std.core.list.removeFirstPlatform_(ats) != null))) {
                break
            }
        }
        running = false
    }
}

fun answerAll(due: salvo.platform.std.core.list.MutList<salvo.SalvoReply>, now: Long) {
    salvo.std.core.list.drain(Unit, due, fun(__leff0_: Unit, r: salvo.SalvoReply) {
        return salvo.SalvoSched.replyWire(r, salvo.std.time.Fired(at = salvo.std.time.Tick(nanos = now)), salvo.std.time.__Codec_Fired_)
    })
}

interface Wheel {
    fun run()
    interface Message
    class Run : Message
}

object __Codec_Wheel_Run_ : salvo.WireCodec<Wheel.Run> {
    override fun enc(v: Wheel.Run, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Wheel.Run = Wheel.Run()
}

class __Mon_Wheel_(
    private val inner: Wheel,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Wheel {
    override fun run() {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.run() } finally { lock.unlock() }
    }
}

class Wheeling : Wheel {
    val __mailboxCapacity_: Int = 2
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Wheeling_> = kotlin.collections.mutableMapOf()
    override fun run() {
        __module_use0_0_.wheelParker(salvo.std.runtime.thisParkerPlatform_())
        while (true) {
            val now: Long = salvo.std.runtime.nowNanos()
            val due: salvo.platform.std.core.list.MutList<salvo.SalvoReply> = __module_use0_0_.takeDue(now)
            salvo.std.runtime.timers.answerAll(due, now)
            val until: Long? = __module_use0_0_.nextDeadline()
            if ((until == null)) {
                return
            }
            val untilSome: Long = until!!
            val wait: Long = (untilSome - salvo.std.runtime.nowNanos())
            if ((wait > 0L)) {
                salvo.std.runtime.parkNanosPlatform_(salvo.std.runtime.thisParkerPlatform_(), wait)
            }
        }
        throw AssertionError("salvo: unreachable at std.runtime.timers:172:9")
    }
}

class __Actor_Wheeling_(private val handler: Wheeling) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.std.runtime.timers.__dispatch_Wheeling_Wheel_(handler, msg as __Msg_Wheel_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            else -> {}
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Wheel_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Wheel__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

fun afterNanos(delay: Long, done: salvo.SalvoReply) {
    var wait: Long = delay
    if ((wait < 0L)) {
        wait = 0L
    }
    if (salvo.std.runtime.virtualRuntime()) {
        if (__module_use0_0_.register((salvo.std.runtime.nowNanos() + wait), done)) {
            salvo.std.runtime.timers.armClock()
        }
        return
    }
    if (__module_use0_0_.register((salvo.std.runtime.nowNanos() + wait), done)) {
        __module_use1_.run()
        return
    }
    val p: salvo.platform.std.runtime.Parker? = __module_use0_0_.waker()
    if ((p != null)) {
        val pParker: salvo.platform.std.runtime.Parker = p!!
        salvo.std.runtime.unparkPlatform_(pParker)
    }
}

fun armClock() {
    salvo.std.runtime.onClock(salvo.std.runtime.mintTaskOn(salvo.std.runtime.mainPool(), salvo.std.runtime.bodyOfPlatform_(fun(kind: Int, slot: Long, value: salvo.platform.std.runtime.Dyn) {
        salvo.std.runtime.dropDynPlatform_(value)
        salvo.std.runtime.timers.advance()
    })))
}

fun advance() {
    val until: Long? = __module_use0_0_.nextDeadline()
    if ((until != null)) {
        val at: Long = until!!
        salvo.std.runtime.setVirtualNow(at)
        val now: Long = salvo.std.runtime.nowNanos()
        val due: salvo.platform.std.core.list.MutList<salvo.SalvoReply> = __module_use0_0_.takeDue(now)
        salvo.std.runtime.timers.answerAll(due, now)
        if ((__module_use0_0_.nextDeadline() != null)) {
            salvo.std.runtime.timers.armClock()
        }
    }
}

fun resetTimers() {
    __module_use0_0_.clear()
}


sealed class __Msg_Wheel_ {
    class Run() : __Msg_Wheel_()
}

object __Codec___Msg_Wheel__ : salvo.WireCodec<__Msg_Wheel_> {
    override fun enc(v: __Msg_Wheel_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Wheel_.Run -> { salvo.StrCodec.enc("run", out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Wheel_ = when (salvo.StrCodec.dec(inp)) {
            "run" -> __Msg_Wheel_.Run()
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Wheel_: String = "df3353758a650c52"


sealed class __Cont_Wheeling_ {
}

class __Stub_Wheel_(private val addr_: Int) : Wheel {
    override fun run() {
        salvo.SalvoSched.sendWire(addr_, __Msg_Wheel_.Run(), __PROTO_Wheel_, __Codec___Msg_Wheel__)
    }
}

fun __dispatch_Wheeling_Wheel_(__handler_: Wheeling, __msg_: __Msg_Wheel_) {
    when {
        (__msg_ is __Msg_Wheel_.Run) -> {
            __handler_.run()
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

