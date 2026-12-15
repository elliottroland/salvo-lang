package salvo.std.time

data class Duration(
    val nanos: Long,
)

object __Codec_Duration_ : salvo.WireCodec<Duration> {
    override fun enc(v: Duration, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.nanos, out)
    }
    override fun dec(inp: salvo.WireIn): Duration = Duration(salvo.LongCodec.dec(inp))
}

data class Instant(
    val nanos: Long,
)

object __Codec_Instant_ : salvo.WireCodec<Instant> {
    override fun enc(v: Instant, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.nanos, out)
    }
    override fun dec(inp: salvo.WireIn): Instant = Instant(salvo.LongCodec.dec(inp))
}

data class Tick(
    val nanos: Long,
)

object __Codec_Tick_ : salvo.WireCodec<Tick> {
    override fun enc(v: Tick, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.nanos, out)
    }
    override fun dec(inp: salvo.WireIn): Tick = Tick(salvo.LongCodec.dec(inp))
}

fun nanos(n: Long): Duration {
    return Duration(nanos = n)
}

fun micros(n: Long): Duration {
    return Duration(nanos = (n * 1000L))
}

fun millis(n: Long): Duration {
    return Duration(nanos = (n * 1000000L))
}

fun seconds(n: Long): Duration {
    return Duration(nanos = (n * 1000000000L))
}

fun minutes(n: Long): Duration {
    return Duration(nanos = (n * 60000000000L))
}

fun hours(n: Long): Duration {
    return Duration(nanos = (n * 3600000000000L))
}

fun toNanos(d: Duration): Long {
    return d.nanos
}

fun toMicros(d: Duration): Long {
    return (d.nanos / 1000L)
}

fun toMillis(d: Duration): Long {
    return (d.nanos / 1000000L)
}

fun toSeconds(d: Duration): Long {
    return (d.nanos / 1000000000L)
}

fun plus__Duration_Duration_(d1: Duration, d2: Duration): Duration {
    return Duration(nanos = (d1.nanos + d2.nanos))
}

fun minus__Duration_Duration_(d1: Duration, d2: Duration): Duration {
    return Duration(nanos = (d1.nanos - d2.nanos))
}

fun times(d: Duration, n: Long): Duration {
    return Duration(nanos = (d.nanos * n))
}

fun abs(d: Duration): Duration {
    if ((d.nanos < 0L)) {
        return Duration(nanos = (0L - d.nanos))
    }
    return d
}

fun toStr(d: Duration): String {
    if ((d.nanos < 0L)) {
        val positive: Duration = Duration(nanos = (0L - d.nanos))
        return "-${salvo.std.time.toStr(positive)}"
    }
    if ((d.nanos == 0L)) {
        return "0s"
    }
    if (((d.nanos % 1000000000L) == 0L)) {
        return "${(d.nanos / 1000000000L)}s"
    }
    if (((d.nanos % 1000000L) == 0L)) {
        return "${(d.nanos / 1000000L)}ms"
    }
    if (((d.nanos % 1000L) == 0L)) {
        return "${(d.nanos / 1000L)}us"
    }
    return "${d.nanos}ns"
}

fun epochNano(n: Long): Instant {
    return Instant(nanos = n)
}

fun epochMilli(n: Long): Instant {
    return Instant(nanos = (n * 1000000L))
}

fun epochSecond(n: Long): Instant {
    return Instant(nanos = (n * 1000000000L))
}

fun toEpochNano(at: Instant): Long {
    return at.nanos
}

fun toEpochMilli(at: Instant): Long {
    return (at.nanos / 1000000L)
}

fun toEpochSecond(at: Instant): Long {
    return (at.nanos / 1000000000L)
}

fun between__Instant_Instant_(start: Instant, end: Instant): Duration {
    return Duration(nanos = (end.nanos - start.nanos))
}

fun between__Tick_Tick_(start: Tick, end: Tick): Duration {
    return Duration(nanos = (end.nanos - start.nanos))
}

fun plus__Instant_Duration_(at: Instant, d: Duration): Instant {
    return Instant(nanos = (at.nanos + d.nanos))
}

fun minus__Instant_Duration_(at: Instant, d: Duration): Instant {
    return Instant(nanos = (at.nanos - d.nanos))
}

fun plus__Tick_Duration_(at: Tick, d: Duration): Tick {
    return Tick(nanos = (at.nanos + d.nanos))
}

fun minus__Tick_Duration_(at: Tick, d: Duration): Tick {
    return Tick(nanos = (at.nanos - d.nanos))
}

interface Ticker {
    fun tick(): Tick
}

class __Mon_Ticker_(
    private val inner: Ticker,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Ticker {
    override fun tick(): Tick {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.tick() } finally { lock.unlock() }
    }
}

interface Clock {
    fun now(): Instant
    fun toInstant(at: Tick): Instant
    fun toTick(at: Instant): Tick
}

class __Mon_Clock_(
    private val inner: Clock,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Clock {
    override fun now(): Instant {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.now() } finally { lock.unlock() }
    }
    override fun toInstant(at: Tick): Instant {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.toInstant(at) } finally { lock.unlock() }
    }
    override fun toTick(at: Instant): Tick {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.toTick(at) } finally { lock.unlock() }
    }
}

fun elapsed(ticker_: Ticker, since: Tick): Duration {
    return salvo.std.time.between__Tick_Tick_(since, ticker_.tick())
}

class DefaultTicker : Ticker {
    override fun tick(): Tick {
        return Tick(nanos = salvo.std.time.monotonicNanos())
    }
}

class DefaultClock : Clock {
    var baseTick: Long = salvo.std.time.monotonicNanos()
    var baseEpoch: Long = salvo.std.time.epochNanosPlatform_()
    override fun now(): Instant {
        return Instant(nanos = salvo.std.time.epochNanosPlatform_())
    }
    override fun toInstant(at: Tick): Instant {
        return Instant(nanos = (baseEpoch + (at.nanos - baseTick)))
    }
    override fun toTick(at: Instant): Tick {
        return Tick(nanos = (baseTick + (at.nanos - baseEpoch)))
    }
}

fun monotonicNanos(): Long {
    return salvo.std.runtime.nowNanos()
}

fun epochNanosPlatform_(): Long = salvo.platform.std.time.epochNanos()

data class Fired(
    val at: Tick,
)

object __Codec_Fired_ : salvo.WireCodec<Fired> {
    override fun enc(v: Fired, out: salvo.WireOut) {
        __Codec_Tick_.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): Fired = Fired(__Codec_Tick_.dec(inp))
}

interface Timer {
    fun after(wait: Duration, done: salvo.SalvoReply)
    interface Message
    data class After(
        val wait: Duration,
        val done: salvo.SalvoReply,
    ) : Message
}

object __Codec_Timer_After_ : salvo.WireCodec<Timer.After> {
    override fun enc(v: Timer.After, out: salvo.WireOut) {
        __Codec_Duration_.enc(v.wait, out)
        salvo.ReplyCodec.enc(v.done, out)
    }
    override fun dec(inp: salvo.WireIn): Timer.After = Timer.After(__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp))
}

class __Mon_Timer_(
    private val inner: Timer,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Timer {
    override fun after(wait: Duration, done: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.after(wait, done) } finally { lock.unlock() }
    }
}

class DefaultTimer : Timer {
    val __mailboxCapacity_: Int = 64
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_DefaultTimer_> = kotlin.collections.mutableMapOf()
    override fun after(wait: Duration, done: salvo.SalvoReply) {
        salvo.std.runtime.timers.afterNanos(wait.nanos, done)
    }
}

class __Actor_DefaultTimer_(private val handler: DefaultTimer) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.std.time.__dispatch_DefaultTimer_Timer_(handler, msg as __Msg_Timer_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_DefaultTimer_.After -> handler.after(c.wait, value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_DefaultTimer_.After -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Timer_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Timer__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

interface TimerCtl {
    fun advance(by: Duration)
    interface Message
    data class Advance(
        val by: Duration,
    ) : Message
}

object __Codec_TimerCtl_Advance_ : salvo.WireCodec<TimerCtl.Advance> {
    override fun enc(v: TimerCtl.Advance, out: salvo.WireOut) {
        __Codec_Duration_.enc(v.by, out)
    }
    override fun dec(inp: salvo.WireIn): TimerCtl.Advance = TimerCtl.Advance(__Codec_Duration_.dec(inp))
}

class __Mon_TimerCtl_(
    private val inner: TimerCtl,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : TimerCtl {
    override fun advance(by: Duration) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.advance(by) } finally { lock.unlock() }
    }
}

class ManualTime : Timer, TimerCtl {
    val __mailboxCapacity_: Int = 64
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_ManualTime_> = kotlin.collections.mutableMapOf()
    var now: Long = 0L
    var deadlines: salvo.platform.std.core.list.MutList<Long> = mutableListOf<Long>()
    var pending: salvo.platform.std.core.list.MutList<salvo.SalvoReply> = mutableListOf<salvo.SalvoReply>()
    override fun after(wait: Duration, done: salvo.SalvoReply) {
        if ((wait.nanos <= 0L)) {
            salvo.SalvoSched.replyWire(done, Fired(at = Tick(nanos = now)), __Codec_Fired_)
        } else {
            salvo.std.core.list.addPlatform_(deadlines, (now + wait.nanos))
            salvo.std.core.list.addPlatform_(pending, done)
        }
    }
    override fun advance(by: Duration) {
        val target: Long = (now + by.nanos)
        while (true) {
            val __subject__1_: Int? = salvo.std.time.earliestDue(deadlines, target)
            if (!((__subject__1_ != null))) {
                break
            }
            val at: Int = __subject__1_!!
            val deadline: Long = kotlin.run {
                val __pick1_: Long? = salvo.std.core.list.getPlatform_(deadlines, at)
                when {
                    (__pick1_ != null) -> {
                        val __pick1__2_: Long = __pick1_!!
                        __pick1__2_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.time:694:55")
                    }
                }
            }
            salvo.std.core.list.removeAtPlatform_(deadlines, at)
            now = deadline
            val __subject__3_: salvo.SalvoReply? = salvo.std.core.list.removeAtPlatform_(pending, at)
            if ((__subject__3_ != null)) {
                val token: salvo.SalvoReply = __subject__3_!!
                salvo.SalvoSched.replyWire(token, Fired(at = Tick(nanos = deadline)), __Codec_Fired_)
            }
        }
        now = target
    }
}

class __Actor_ManualTime_(private val handler: ManualTime) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        when (msg) {
            is __Msg_Timer_ -> salvo.std.time.__dispatch_ManualTime_Timer_(handler, msg)
            is __Msg_TimerCtl_ -> salvo.std.time.__dispatch_ManualTime_TimerCtl_(handler, msg)
            else -> kotlin.error("a message of one of this actor's protocols")
        }
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_ManualTime_.After -> handler.after(c.wait, value as salvo.SalvoReply)
            is __Cont_ManualTime_.Advance -> handler.advance(value as Duration)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_ManualTime_.After -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_ManualTime_.Advance -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), __Codec_Duration_) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Timer_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Timer__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                __PROTO_TimerCtl_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_TimerCtl__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

fun earliestDue(deadlines: List<Long>, target: Long): Int? {
    var best: Int = (-1)
    var bestAt: Long = 0L
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(deadlines)))) {
            break
        }
        val at: Long = kotlin.run {
            val __pick2_: Long? = salvo.std.core.list.getPlatform_(deadlines, i)
            when {
                (__pick2_ != null) -> {
                    val __pick2__1_: Long = __pick2_!!
                    __pick2__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.time:719:44")
                }
            }
        }
        if (((at <= target) && ((best < 0) || (at < bestAt)))) {
            best = i
            bestAt = at
        }
        i = (i + 1)
    }
    if ((best < 0)) {
        return null
    }
    return best
}

fun cmp__Duration_Duration_(a: Duration, b: Duration): Int {
    val c: Int = (a.nanos).compareTo(b.nanos)
    if ((c != 0)) {
        return c
    }
    return 0
}

fun hash__Duration_(value: Duration): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.nanos).hashCode().toLong())
    return h
}

fun eq__Duration_Duration_(a: Duration, b: Duration): Boolean {
    if (!(((a.nanos) == (b.nanos)))) {
        return false
    }
    return true
}

fun cmp__Instant_Instant_(a: Instant, b: Instant): Int {
    val c: Int = (a.nanos).compareTo(b.nanos)
    if ((c != 0)) {
        return c
    }
    return 0
}

fun hash__Instant_(value: Instant): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.nanos).hashCode().toLong())
    return h
}

fun eq__Instant_Instant_(a: Instant, b: Instant): Boolean {
    if (!(((a.nanos) == (b.nanos)))) {
        return false
    }
    return true
}

fun cmp__Tick_Tick_(a: Tick, b: Tick): Int {
    val c: Int = (a.nanos).compareTo(b.nanos)
    if ((c != 0)) {
        return c
    }
    return 0
}

fun hash__Tick_(value: Tick): Long {
    var h: Long = 17L
    h = salvo.std.core.compare.mixHash(h, (value.nanos).hashCode().toLong())
    return h
}

fun eq__Tick_Tick_(a: Tick, b: Tick): Boolean {
    if (!(((a.nanos) == (b.nanos)))) {
        return false
    }
    return true
}


sealed class __Msg_Timer_ {
    class After(val wait: Duration, val done: salvo.SalvoReply) : __Msg_Timer_()
}

object __Codec___Msg_Timer__ : salvo.WireCodec<__Msg_Timer_> {
    override fun enc(v: __Msg_Timer_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Timer_.After -> { salvo.StrCodec.enc("after", out); __Codec_Duration_.enc(v.wait, out); salvo.ReplyCodec.enc(v.done, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Timer_ = when (salvo.StrCodec.dec(inp)) {
            "after" -> __Msg_Timer_.After(__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Timer_: String = "d0432e460a159011"


sealed class __Msg_TimerCtl_ {
    class Advance(val by: Duration) : __Msg_TimerCtl_()
}

object __Codec___Msg_TimerCtl__ : salvo.WireCodec<__Msg_TimerCtl_> {
    override fun enc(v: __Msg_TimerCtl_, out: salvo.WireOut) {
        when (v) {
            is __Msg_TimerCtl_.Advance -> { salvo.StrCodec.enc("advance", out); __Codec_Duration_.enc(v.by, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_TimerCtl_ = when (salvo.StrCodec.dec(inp)) {
            "advance" -> __Msg_TimerCtl_.Advance(__Codec_Duration_.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_TimerCtl_: String = "93f92d20477305ad"


sealed class __Cont_DefaultTimer_ {
    class After(val wait: Duration) : __Cont_DefaultTimer_()
}


sealed class __Cont_ManualTime_ {
    class After(val wait: Duration) : __Cont_ManualTime_()
    class Advance() : __Cont_ManualTime_()
}

class __Stub_Timer_(private val addr_: Int) : Timer {
    override fun after(wait: Duration, done: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Timer_.After(wait, done), __PROTO_Timer_, __Codec___Msg_Timer__)
    }
}

class __Stub_TimerCtl_(private val addr_: Int) : TimerCtl {
    override fun advance(by: Duration) {
        salvo.SalvoSched.sendWire(addr_, __Msg_TimerCtl_.Advance(by), __PROTO_TimerCtl_, __Codec___Msg_TimerCtl__)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_DefaultTimer_Timer_(__handler_: DefaultTimer, __msg_: __Msg_Timer_) {
    when {
        (__msg_ is __Msg_Timer_.After) -> {
            val wait = (__msg_ as __Msg_Timer_.After).wait
            val done = (__msg_ as __Msg_Timer_.After).done
            __handler_.after(wait, done)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_ManualTime_Timer_(__handler_: ManualTime, __msg_: __Msg_Timer_) {
    when {
        (__msg_ is __Msg_Timer_.After) -> {
            val wait = (__msg_ as __Msg_Timer_.After).wait
            val done = (__msg_ as __Msg_Timer_.After).done
            __handler_.after(wait, done)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_ManualTime_TimerCtl_(__handler_: ManualTime, __msg_: __Msg_TimerCtl_) {
    when {
        (__msg_ is __Msg_TimerCtl_.Advance) -> {
            val by = (__msg_ as __Msg_TimerCtl_.Advance).by
            __handler_.advance(by)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

