package salvo.main

fun verdict(started: salvo.std.time.Tick, at: salvo.std.time.Tick, budget: salvo.std.time.Duration): String {
    val took: salvo.std.time.Duration = salvo.std.time.between__Tick_Tick_(started, at)
    if ((salvo.std.time.cmp__Duration_Duration_(took, budget) > 0)) {
        return "late by ${salvo.std.time.toStr(salvo.std.time.minus__Duration_Duration_(took, budget))}"
    }
    return "in time, ${salvo.std.time.toStr(salvo.std.time.minus__Duration_Duration_(budget, took))} to spare"
}

fun overdue(ticker_: salvo.std.time.Ticker, started: salvo.std.time.Tick, budget: salvo.std.time.Duration): Boolean {
    return (salvo.std.time.cmp__Duration_Duration_(salvo.std.time.elapsed(ticker_, started), budget) > 0)
}

class SteppingTicker(private val step: salvo.std.time.Duration) : salvo.std.time.Ticker {
    var at: Long = 0L
    override fun tick(): salvo.std.time.Tick {
        at = (at + step.nanos)
        return salvo.std.time.Tick(nanos = at)
    }
}

interface Session {
    fun open(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply)
    fun expire(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply, f: salvo.std.time.Fired)
    interface Message
    data class Open(
        val started: salvo.std.time.Tick,
        val budget: salvo.std.time.Duration,
        val out: salvo.SalvoReply,
    ) : Message
    data class Expire(
        val started: salvo.std.time.Tick,
        val budget: salvo.std.time.Duration,
        val out: salvo.SalvoReply,
        val f: salvo.std.time.Fired,
    ) : Message
}

object __Codec_Session_Open_ : salvo.WireCodec<Session.Open> {
    override fun enc(v: Session.Open, out: salvo.WireOut) {
        salvo.std.time.__Codec_Tick_.enc(v.started, out)
        salvo.std.time.__Codec_Duration_.enc(v.budget, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Session.Open = Session.Open(salvo.std.time.__Codec_Tick_.dec(inp), salvo.std.time.__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp))
}

object __Codec_Session_Expire_ : salvo.WireCodec<Session.Expire> {
    override fun enc(v: Session.Expire, out: salvo.WireOut) {
        salvo.std.time.__Codec_Tick_.enc(v.started, out)
        salvo.std.time.__Codec_Duration_.enc(v.budget, out)
        salvo.ReplyCodec.enc(v.out, out)
        salvo.std.time.__Codec_Fired_.enc(v.f, out)
    }
    override fun dec(inp: salvo.WireIn): Session.Expire = Session.Expire(salvo.std.time.__Codec_Tick_.dec(inp), salvo.std.time.__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp), salvo.std.time.__Codec_Fired_.dec(inp))
}

class __Mon_Session_(
    private val inner: Session,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Session {
    override fun open(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.open(started, budget, out) } finally { lock.unlock() }
    }
    override fun expire(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply, f: salvo.std.time.Fired) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.expire(started, budget, out, f) } finally { lock.unlock() }
    }
}

class Sessions(private val __dep0_: salvo.std.time.Timer) : Session {
    val __mailboxCapacity_: Int = 8
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Sessions_> = kotlin.collections.mutableMapOf()
    override fun open(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply) {
        __dep0_.after(salvo.std.time.plus__Duration_Duration_(budget, salvo.std.time.seconds(1L)), kotlin.run { val (__r_, __s_) = salvo.SalvoSched.mint(__addr_!!); __parked_[__s_] = __Cont_Sessions_.Expire(started, budget, out); __r_ })
    }
    override fun expire(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply, f: salvo.std.time.Fired) {
        salvo.SalvoSched.replyWire(out, salvo.main.verdict(started, f.at, budget), salvo.StrCodec)
    }
}

class __Actor_Sessions_(private val handler: Sessions) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Sessions_Session_(handler, msg as __Msg_Session_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Sessions_.Open -> handler.open(c.started, c.budget, value as salvo.SalvoReply)
            is __Cont_Sessions_.Expire -> handler.expire(c.started, c.budget, c.out, value as salvo.std.time.Fired)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Sessions_.Open -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_Sessions_.Expire -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.time.__Codec_Fired_) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Session_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Session__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class TestTicker(private val timer: Int) : salvo.std.time.Ticker {
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun tick(): salvo.std.time.Tick {
        val fired: salvo.std.time.Fired = kotlin.run {
            val (answer, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.time.__Codec_Fired_) })
            salvo.SalvoSched.sendWire(timer, salvo.std.time.__Msg_Timer_.After(salvo.std.time.nanos(0L), answer), salvo.std.time.__PROTO_Timer_, salvo.std.time.__Codec___Msg_Timer__)
            salvo.SalvoSched.awaitReply(__wid_) as salvo.std.time.Fired
        }
        return fired.at
    }
}

interface Sleeper {
    fun nap(wait: salvo.std.time.Duration, out: salvo.SalvoReply)
    fun woke(started: salvo.std.time.Tick, out: salvo.SalvoReply, f: salvo.std.time.Fired)
    interface Message
    data class Nap(
        val wait: salvo.std.time.Duration,
        val out: salvo.SalvoReply,
    ) : Message
    data class Woke(
        val started: salvo.std.time.Tick,
        val out: salvo.SalvoReply,
        val f: salvo.std.time.Fired,
    ) : Message
}

object __Codec_Sleeper_Nap_ : salvo.WireCodec<Sleeper.Nap> {
    override fun enc(v: Sleeper.Nap, out: salvo.WireOut) {
        salvo.std.time.__Codec_Duration_.enc(v.wait, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Sleeper.Nap = Sleeper.Nap(salvo.std.time.__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp))
}

object __Codec_Sleeper_Woke_ : salvo.WireCodec<Sleeper.Woke> {
    override fun enc(v: Sleeper.Woke, out: salvo.WireOut) {
        salvo.std.time.__Codec_Tick_.enc(v.started, out)
        salvo.ReplyCodec.enc(v.out, out)
        salvo.std.time.__Codec_Fired_.enc(v.f, out)
    }
    override fun dec(inp: salvo.WireIn): Sleeper.Woke = Sleeper.Woke(salvo.std.time.__Codec_Tick_.dec(inp), salvo.ReplyCodec.dec(inp), salvo.std.time.__Codec_Fired_.dec(inp))
}

class __Mon_Sleeper_(
    private val inner: Sleeper,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Sleeper {
    override fun nap(wait: salvo.std.time.Duration, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.nap(wait, out) } finally { lock.unlock() }
    }
    override fun woke(started: salvo.std.time.Tick, out: salvo.SalvoReply, f: salvo.std.time.Fired) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.woke(started, out, f) } finally { lock.unlock() }
    }
}

class Napping(private val __dep0_: salvo.std.time.Timer, private val __dep1_: salvo.std.time.Ticker) : Sleeper {
    val __mailboxCapacity_: Int = 8
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Napping_> = kotlin.collections.mutableMapOf()
    override fun nap(wait: salvo.std.time.Duration, out: salvo.SalvoReply) {
        __dep0_.after(wait, kotlin.run { val (__r_, __s_) = salvo.SalvoSched.mint(__addr_!!); __parked_[__s_] = __Cont_Napping_.Woke(__dep1_.tick(), out); __r_ })
    }
    override fun woke(started: salvo.std.time.Tick, out: salvo.SalvoReply, f: salvo.std.time.Fired) {
        salvo.SalvoSched.replyWire(out, "napped ${salvo.std.time.toStr(salvo.std.time.elapsed(__dep1_, started))}", salvo.StrCodec)
    }
}

class __Actor_Napping_(private val handler: Napping) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Napping_Sleeper_(handler, msg as __Msg_Sleeper_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Napping_.Nap -> handler.nap(c.wait, value as salvo.SalvoReply)
            is __Cont_Napping_.Woke -> handler.woke(c.started, c.out, value as salvo.std.time.Fired)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Napping_.Nap -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_Napping_.Woke -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.time.__Codec_Fired_) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Sleeper_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Sleeper__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    salvo.SalvoSched.setProtocols(kotlin.collections.listOf(kotlin.Pair("Faults", salvo.std.core.actor.__PROTO_Faults_), kotlin.Pair("Session", salvo.main.__PROTO_Session_), kotlin.Pair("Sleeper", salvo.main.__PROTO_Sleeper_), kotlin.Pair("Timer", salvo.std.time.__PROTO_Timer_), kotlin.Pair("TimerCtl", salvo.std.time.__PROTO_TimerCtl_), kotlin.Pair("Wheel", salvo.std.runtime.timers.__PROTO_Wheel_)))
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val budget: salvo.std.time.Duration = salvo.std.time.millis(1500L)
    salvo.std.core.console.println__Str_(__handle__2_, "budget ${salvo.std.time.toStr(budget)}, doubled ${salvo.std.time.toStr(salvo.std.time.times(budget, 2L))}, in millis ${salvo.std.time.toMillis(budget)}")
    val stamp: salvo.std.time.Instant = salvo.std.time.epochMilli(1700000000000L)
    salvo.std.core.console.println__Str_(__handle__2_, "stamp ${salvo.std.time.toEpochSecond(stamp)}s, a minute later ${salvo.std.time.toEpochSecond(salvo.std.time.plus__Instant_Duration_(stamp, salvo.std.time.minutes(1L)))}s")
    val __use__3_: salvo.std.time.DefaultClock = salvo.std.time.DefaultClock()
    val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__4_: salvo.std.time.Clock = salvo.std.time.__Mon_Clock_(__use__3_, __lock___use__3__)
    val __use__5_: salvo.std.time.DefaultTicker = salvo.std.time.DefaultTicker()
    val __lock___use__5__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__6_: salvo.std.time.Ticker = salvo.std.time.__Mon_Ticker_(__use__5_, __lock___use__5__)
    salvo.std.core.console.println__Str_(__handle__2_, "wall clock is set: ${(salvo.std.time.toEpochSecond(__handle__4_.now()) > 1600000000L)}")
    val __use__7_: SteppingTicker = SteppingTicker(step = salvo.std.time.millis(500L))
    val __lock___use__7__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__8_: salvo.std.time.Ticker = salvo.std.time.__Mon_Ticker_(__use__7_, __lock___use__7__)
    val started: salvo.std.time.Tick = __handle__8_.tick()
    salvo.std.core.console.println__Str_(__handle__2_, "overdue after one more read: ${salvo.main.overdue(__handle__8_, started, budget)}")
    salvo.std.core.console.println__Str_(__handle__2_, "overdue after three: ${salvo.main.overdue(__handle__8_, started, budget)} ${salvo.main.overdue(__handle__8_, started, budget)} ${salvo.main.overdue(__handle__8_, started, budget)}")
    salvo.std.core.console.println__Str_(__handle__2_, salvo.main.verdict(salvo.std.time.Tick(nanos = 0L), salvo.std.time.Tick(nanos = 1000000000L), budget))
    salvo.std.core.console.println__Str_(__handle__2_, salvo.main.verdict(salvo.std.time.Tick(nanos = 0L), salvo.std.time.Tick(nanos = 2000000000L), budget))
    val p: Int = salvo.std.core.actor.pool(1)
    val __destructured__9_: kotlin.Pair<Int, Int> = kotlin.run { val __h_ = salvo.std.time.ManualTime(); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, salvo.std.time.__Actor_ManualTime_(__h_), salvo.std.time.__Actor_ManualTime_.__DECODE_); kotlin.Pair(__a_, __a_) }
    val timer: Int = __destructured__9_.first
    val ctl: Int = __destructured__9_.second
    val sessions: Int = kotlin.run { val __h_ = Sessions(salvo.std.time.__Stub_Timer_(timer)); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Sessions_(__h_), __Actor_Sessions_.__DECODE_); __a_ }
    val outcome: String = kotlin.run {
        val (answer, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
        salvo.SalvoSched.sendWire(sessions, __Msg_Session_.Open(salvo.std.time.Tick(nanos = 0L), budget, answer), __PROTO_Session_, __Codec___Msg_Session__)
        kotlin.run {
            val (settled, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.core.actor.__Codec_Idle_) })
            salvo.std.core.actor.onIdle(p, settled)
            salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.actor.Idle
        }
        salvo.SalvoSched.sendWire(ctl, salvo.std.time.__Msg_TimerCtl_.Advance(salvo.std.time.millis(2500L)), salvo.std.time.__PROTO_TimerCtl_, salvo.std.time.__Codec___Msg_TimerCtl__)
        salvo.SalvoSched.awaitReply(__wid_) as String
    }
    salvo.std.core.console.println__Str_(__handle__2_, "session: ${outcome}")
    val sleeper: Int = kotlin.run { val __h_ = Napping(salvo.std.time.__Stub_Timer_(timer), salvo.std.time.__Mon_Ticker_(TestTicker(timer = timer))); val __a_ = salvo.SalvoSched.spawn(salvo.SalvoSched.thread(), __h_.__mailboxCapacity_, __Actor_Napping_(__h_), __Actor_Napping_.__DECODE_); __a_ }
    val napped: String = kotlin.run {
        val (answer, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
        salvo.SalvoSched.sendWire(sleeper, __Msg_Sleeper_.Nap(salvo.std.time.seconds(2L), answer), __PROTO_Sleeper_, __Codec___Msg_Sleeper__)
        kotlin.run {
            val (settled, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.core.actor.__Codec_Idle_) })
            salvo.std.core.actor.onIdle(p, settled)
            salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.actor.Idle
        }
        salvo.SalvoSched.sendWire(ctl, salvo.std.time.__Msg_TimerCtl_.Advance(salvo.std.time.seconds(2L)), salvo.std.time.__PROTO_TimerCtl_, salvo.std.time.__Codec___Msg_TimerCtl__)
        salvo.SalvoSched.awaitReply(__wid_) as String
    }
    salvo.std.core.console.println__Str_(__handle__2_, napped)
}


sealed class __Msg_Session_ {
    class Open(val started: salvo.std.time.Tick, val budget: salvo.std.time.Duration, val out: salvo.SalvoReply) : __Msg_Session_()
    class Expire(val started: salvo.std.time.Tick, val budget: salvo.std.time.Duration, val out: salvo.SalvoReply, val f: salvo.std.time.Fired) : __Msg_Session_()
}

object __Codec___Msg_Session__ : salvo.WireCodec<__Msg_Session_> {
    override fun enc(v: __Msg_Session_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Session_.Open -> { salvo.StrCodec.enc("open", out); salvo.std.time.__Codec_Tick_.enc(v.started, out); salvo.std.time.__Codec_Duration_.enc(v.budget, out); salvo.ReplyCodec.enc(v.out, out) }
            is __Msg_Session_.Expire -> { salvo.StrCodec.enc("expire", out); salvo.std.time.__Codec_Tick_.enc(v.started, out); salvo.std.time.__Codec_Duration_.enc(v.budget, out); salvo.ReplyCodec.enc(v.out, out); salvo.std.time.__Codec_Fired_.enc(v.f, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Session_ = when (salvo.StrCodec.dec(inp)) {
            "open" -> __Msg_Session_.Open(salvo.std.time.__Codec_Tick_.dec(inp), salvo.std.time.__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp))
            "expire" -> __Msg_Session_.Expire(salvo.std.time.__Codec_Tick_.dec(inp), salvo.std.time.__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp), salvo.std.time.__Codec_Fired_.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Session_: String = "45befca3b90d963c"


sealed class __Msg_Sleeper_ {
    class Nap(val wait: salvo.std.time.Duration, val out: salvo.SalvoReply) : __Msg_Sleeper_()
    class Woke(val started: salvo.std.time.Tick, val out: salvo.SalvoReply, val f: salvo.std.time.Fired) : __Msg_Sleeper_()
}

object __Codec___Msg_Sleeper__ : salvo.WireCodec<__Msg_Sleeper_> {
    override fun enc(v: __Msg_Sleeper_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Sleeper_.Nap -> { salvo.StrCodec.enc("nap", out); salvo.std.time.__Codec_Duration_.enc(v.wait, out); salvo.ReplyCodec.enc(v.out, out) }
            is __Msg_Sleeper_.Woke -> { salvo.StrCodec.enc("woke", out); salvo.std.time.__Codec_Tick_.enc(v.started, out); salvo.ReplyCodec.enc(v.out, out); salvo.std.time.__Codec_Fired_.enc(v.f, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Sleeper_ = when (salvo.StrCodec.dec(inp)) {
            "nap" -> __Msg_Sleeper_.Nap(salvo.std.time.__Codec_Duration_.dec(inp), salvo.ReplyCodec.dec(inp))
            "woke" -> __Msg_Sleeper_.Woke(salvo.std.time.__Codec_Tick_.dec(inp), salvo.ReplyCodec.dec(inp), salvo.std.time.__Codec_Fired_.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Sleeper_: String = "2385b53950dcbd9c"


sealed class __Cont_Sessions_ {
    class Open(val started: salvo.std.time.Tick, val budget: salvo.std.time.Duration) : __Cont_Sessions_()
    class Expire(val started: salvo.std.time.Tick, val budget: salvo.std.time.Duration, val out: salvo.SalvoReply) : __Cont_Sessions_()
}


sealed class __Cont_Napping_ {
    class Nap(val wait: salvo.std.time.Duration) : __Cont_Napping_()
    class Woke(val started: salvo.std.time.Tick, val out: salvo.SalvoReply) : __Cont_Napping_()
}

class __Stub_Session_(private val addr_: Int) : Session {
    override fun open(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Session_.Open(started, budget, out), __PROTO_Session_, __Codec___Msg_Session__)
    }
    override fun expire(started: salvo.std.time.Tick, budget: salvo.std.time.Duration, out: salvo.SalvoReply, f: salvo.std.time.Fired) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Session_.Expire(started, budget, out, f), __PROTO_Session_, __Codec___Msg_Session__)
    }
}

class __Stub_Sleeper_(private val addr_: Int) : Sleeper {
    override fun nap(wait: salvo.std.time.Duration, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Sleeper_.Nap(wait, out), __PROTO_Sleeper_, __Codec___Msg_Sleeper__)
    }
    override fun woke(started: salvo.std.time.Tick, out: salvo.SalvoReply, f: salvo.std.time.Fired) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Sleeper_.Woke(started, out, f), __PROTO_Sleeper_, __Codec___Msg_Sleeper__)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Sessions_Session_(__handler_: Sessions, __msg_: __Msg_Session_) {
    when {
        (__msg_ is __Msg_Session_.Open) -> {
            val started = (__msg_ as __Msg_Session_.Open).started
            val budget = (__msg_ as __Msg_Session_.Open).budget
            val out = (__msg_ as __Msg_Session_.Open).out
            __handler_.open(started, budget, out)
        }
        (__msg_ is __Msg_Session_.Expire) -> {
            val started = (__msg_ as __Msg_Session_.Expire).started
            val budget = (__msg_ as __Msg_Session_.Expire).budget
            val out = (__msg_ as __Msg_Session_.Expire).out
            val f = (__msg_ as __Msg_Session_.Expire).f
            __handler_.expire(started, budget, out, f)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Napping_Sleeper_(__handler_: Napping, __msg_: __Msg_Sleeper_) {
    when {
        (__msg_ is __Msg_Sleeper_.Nap) -> {
            val wait = (__msg_ as __Msg_Sleeper_.Nap).wait
            val out = (__msg_ as __Msg_Sleeper_.Nap).out
            __handler_.nap(wait, out)
        }
        (__msg_ is __Msg_Sleeper_.Woke) -> {
            val started = (__msg_ as __Msg_Sleeper_.Woke).started
            val out = (__msg_ as __Msg_Sleeper_.Woke).out
            val f = (__msg_ as __Msg_Sleeper_.Woke).f
            __handler_.woke(started, out, f)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

