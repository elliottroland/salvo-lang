package salvo.main

interface Counter {
    fun bump(n: Int)
    fun total(out: salvo.SalvoReply)
    interface Message
    data class Bump(
        val n: Int,
    ) : Message
    data class Total(
        val out: salvo.SalvoReply,
    ) : Message
}

object __Codec_Counter_Bump_ : salvo.WireCodec<Counter.Bump> {
    override fun enc(v: Counter.Bump, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.n, out)
    }
    override fun dec(inp: salvo.WireIn): Counter.Bump = Counter.Bump(salvo.IntCodec.dec(inp))
}

object __Codec_Counter_Total_ : salvo.WireCodec<Counter.Total> {
    override fun enc(v: Counter.Total, out: salvo.WireOut) {
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Counter.Total = Counter.Total(salvo.ReplyCodec.dec(inp))
}

class __Mon_Counter_(
    private val inner: Counter,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Counter {
    override fun bump(n: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.bump(n) } finally { lock.unlock() }
    }
    override fun total(out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.total(out) } finally { lock.unlock() }
    }
}

class Counting : Counter {
    val __mailboxCapacity_: Int = 8
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Counting_> = kotlin.collections.mutableMapOf()
    var sum: Int = 0
    override fun bump(n: Int) {
        sum = (sum + n)
    }
    override fun total(out: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(out, sum, salvo.IntCodec)
    }
}

class __Actor_Counting_(private val handler: Counting) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Counting_Counter_(handler, msg as __Msg_Counter_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Counting_.Bump -> handler.bump(value as Int)
            is __Cont_Counting_.Total -> handler.total(value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Counting_.Bump -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) })(payload)
            is __Cont_Counting_.Total -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Counter_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Counter__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

interface Ledger {
    fun report(label: String, out: salvo.SalvoReply)
    fun reported(label: String, out: salvo.SalvoReply, total: Int)
    interface Message
    data class Report(
        val label: String,
        val out: salvo.SalvoReply,
    ) : Message
    data class Reported(
        val label: String,
        val out: salvo.SalvoReply,
        val total: Int,
    ) : Message
}

object __Codec_Ledger_Report_ : salvo.WireCodec<Ledger.Report> {
    override fun enc(v: Ledger.Report, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.label, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Ledger.Report = Ledger.Report(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp))
}

object __Codec_Ledger_Reported_ : salvo.WireCodec<Ledger.Reported> {
    override fun enc(v: Ledger.Reported, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.label, out)
        salvo.ReplyCodec.enc(v.out, out)
        salvo.IntCodec.enc(v.total, out)
    }
    override fun dec(inp: salvo.WireIn): Ledger.Reported = Ledger.Reported(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp), salvo.IntCodec.dec(inp))
}

class __Mon_Ledger_(
    private val inner: Ledger,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Ledger {
    override fun report(label: String, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.report(label, out) } finally { lock.unlock() }
    }
    override fun reported(label: String, out: salvo.SalvoReply, total: Int) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.reported(label, out, total) } finally { lock.unlock() }
    }
}

class Bookkeeping(private val __dep0_: Counter) : Ledger {
    val __mailboxCapacity_: Int = 4
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Bookkeeping_> = kotlin.collections.mutableMapOf()
    override fun report(label: String, out: salvo.SalvoReply) {
        __dep0_.total(kotlin.run { val (__r_, __s_) = salvo.SalvoSched.mint(__addr_!!); __parked_[__s_] = __Cont_Bookkeeping_.Reported(label, out); __r_ })
    }
    override fun reported(label: String, out: salvo.SalvoReply, total: Int) {
        salvo.SalvoSched.replyWire(out, "${label}=${total}", salvo.StrCodec)
    }
}

class __Actor_Bookkeeping_(private val handler: Bookkeeping) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Bookkeeping_Ledger_(handler, msg as __Msg_Ledger_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Bookkeeping_.Report -> handler.report(c.label, value as salvo.SalvoReply)
            is __Cont_Bookkeeping_.Reported -> handler.reported(c.label, c.out, value as Int)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Bookkeeping_.Report -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_Bookkeeping_.Reported -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Ledger_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Ledger__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

interface Desk {
    fun ticket(out: salvo.SalvoReply)
    fun serve(name: String)
    fun closeUp(reason: String)
    interface Message
    data class Ticket(
        val out: salvo.SalvoReply,
    ) : Message
    data class Serve(
        val name: String,
    ) : Message
    data class CloseUp(
        val reason: String,
    ) : Message
}

object __Codec_Desk_Ticket_ : salvo.WireCodec<Desk.Ticket> {
    override fun enc(v: Desk.Ticket, out: salvo.WireOut) {
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Desk.Ticket = Desk.Ticket(salvo.ReplyCodec.dec(inp))
}

object __Codec_Desk_Serve_ : salvo.WireCodec<Desk.Serve> {
    override fun enc(v: Desk.Serve, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
    }
    override fun dec(inp: salvo.WireIn): Desk.Serve = Desk.Serve(salvo.StrCodec.dec(inp))
}

object __Codec_Desk_CloseUp_ : salvo.WireCodec<Desk.CloseUp> {
    override fun enc(v: Desk.CloseUp, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.reason, out)
    }
    override fun dec(inp: salvo.WireIn): Desk.CloseUp = Desk.CloseUp(salvo.StrCodec.dec(inp))
}

class __Mon_Desk_(
    private val inner: Desk,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Desk {
    override fun ticket(out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.ticket(out) } finally { lock.unlock() }
    }
    override fun serve(name: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.serve(name) } finally { lock.unlock() }
    }
    override fun closeUp(reason: String) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.closeUp(reason) } finally { lock.unlock() }
    }
}

class Desking(private val room: Int) : Desk {
    val __mailboxCapacity_: Int = room
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Desking_> = kotlin.collections.mutableMapOf()
    var waiting: salvo.platform.std.core.deque.MutDeque<salvo.SalvoReply> = salvo.std.core.deque.Deque_Mut_new_empty()
    override fun ticket(out: salvo.SalvoReply) {
        salvo.std.core.deque.addLastPlatform_(waiting, out)
    }
    override fun serve(name: String) {
        val next: salvo.SalvoReply? = salvo.std.core.deque.removeFirstPlatform_(waiting)
        when {
            (next != null) -> {
                val nextReply: salvo.SalvoReply = next!!
                salvo.SalvoSched.replyWire(nextReply, "served ${name}", salvo.StrCodec)
            }
            (next == null) -> {
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:118:9"))
            }
        }
    }
    override fun closeUp(reason: String) {
        salvo.std.core.deque.drain(Unit, waiting, fun(__leff0_: Unit, r: salvo.SalvoReply) {
            return salvo.SalvoSched.replyWire(r, "closed: ${reason}", salvo.StrCodec)
        })
        waiting = salvo.std.core.deque.Deque_Mut_new_empty()
    }
}

class __Actor_Desking_(private val handler: Desking) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Desking_Desk_(handler, msg as __Msg_Desk_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Desking_.Ticket -> handler.ticket(value as salvo.SalvoReply)
            is __Cont_Desking_.Serve -> handler.serve(value as String)
            is __Cont_Desking_.CloseUp -> handler.closeUp(value as String)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Desking_.Ticket -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_Desking_.Serve -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })(payload)
            is __Cont_Desking_.CloseUp -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Desk_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Desk__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

interface Fragile {
    fun crash()
    interface Message
    class Crash : Message
}

object __Codec_Fragile_Crash_ : salvo.WireCodec<Fragile.Crash> {
    override fun enc(v: Fragile.Crash, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Fragile.Crash = Fragile.Crash()
}

class __Mon_Fragile_(
    private val inner: Fragile,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Fragile {
    override fun crash() {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.crash() } finally { lock.unlock() }
    }
}

class Breaking : Fragile {
    val __mailboxCapacity_: Int = 1
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Breaking_> = kotlin.collections.mutableMapOf()
    override fun crash() {
        val empty: List<Int> = salvo.std.core.list.List_new_empty()
        val boom: Int = kotlin.run {
            val __pick1_: Int? = salvo.std.core.list.List_get_platform_(empty, 7)
            when {
                (__pick1_ != null) -> {
                    val __kept1_: Int = __pick1_!!
                    __kept1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:151:37")
                }
            }
        }
    }
}

class __Actor_Breaking_(private val handler: Breaking) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Breaking_Fragile_(handler, msg as __Msg_Fragile_)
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
                __PROTO_Fragile_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Fragile__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

fun formatted(label: String, out: salvo.SalvoReply, total: Int) {
    salvo.SalvoSched.replyWire(out, "${label} totalled ${total}", salvo.StrCodec)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun reportLine(counter: Int, label: String, out: salvo.SalvoReply) {
    salvo.SalvoSched.sendWire(counter, __Msg_Counter_.Total(kotlin.run { val __c0_ = label; val __c1_ = out; salvo.SalvoSched.mintTask(salvo.SalvoSched.currentPool(), { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) }) { __v_ -> salvo.main.formatted(__c0_, __c1_, __v_ as Int) } }), __PROTO_Counter_, __Codec___Msg_Counter__)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    salvo.SalvoSched.setProtocols(kotlin.collections.listOf(kotlin.Pair("Counter", salvo.main.__PROTO_Counter_), kotlin.Pair("Desk", salvo.main.__PROTO_Desk_), kotlin.Pair("Faults", salvo.std.core.actor.__PROTO_Faults_), kotlin.Pair("Fragile", salvo.main.__PROTO_Fragile_), kotlin.Pair("Ledger", salvo.main.__PROTO_Ledger_)))
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val workers: Int = salvo.std.core.actor.pool(2)
    val counter: Int = kotlin.run { val __h_ = Counting(); val __a_ = salvo.SalvoSched.spawn(workers, __h_.__mailboxCapacity_, __Actor_Counting_(__h_), __Actor_Counting_.__DECODE_); __a_ }
    salvo.SalvoSched.sendWire(counter, __Msg_Counter_.Bump(2), __PROTO_Counter_, __Codec___Msg_Counter__)
    salvo.SalvoSched.sendWire(counter, __Msg_Counter_.Bump(3), __PROTO_Counter_, __Codec___Msg_Counter__)
    val sum: Int = kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) })
        salvo.SalvoSched.sendWire(counter, __Msg_Counter_.Total(out), __PROTO_Counter_, __Codec___Msg_Counter__)
        salvo.SalvoSched.awaitReply(__wid_) as Int
    }
    salvo.std.core.console.Str_println(__handle__2_, "1. counter total is ${sum}")
    val ledger: Int = kotlin.run { val __h_ = Bookkeeping(__Stub_Counter_(counter)); val __a_ = salvo.SalvoSched.spawn(workers, __h_.__mailboxCapacity_, __Actor_Bookkeeping_(__h_), __Actor_Bookkeeping_.__DECODE_); __a_ }
    val line: String = kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
        salvo.SalvoSched.sendWire(ledger, __Msg_Ledger_.Report("counter", out), __PROTO_Ledger_, __Codec___Msg_Ledger__)
        salvo.SalvoSched.awaitReply(__wid_) as String
    }
    salvo.std.core.console.Str_println(__handle__2_, "3. ledger says ${line}")
    val desk: Int = kotlin.run { val __h_ = Desking(room = 8); val __a_ = salvo.SalvoSched.spawn(workers, __h_.__mailboxCapacity_, __Actor_Desking_(__h_), __Actor_Desking_.__DECODE_); __a_ }
    val first: String = kotlin.run {
        val (a, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
        salvo.SalvoSched.sendWire(desk, __Msg_Desk_.Ticket(a), __PROTO_Desk_, __Codec___Msg_Desk__)
        val second: String = kotlin.run {
            val (b, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
            salvo.SalvoSched.sendWire(desk, __Msg_Desk_.Ticket(b), __PROTO_Desk_, __Codec___Msg_Desk__)
            salvo.SalvoSched.sendWire(desk, __Msg_Desk_.Serve("ada"), __PROTO_Desk_, __Codec___Msg_Desk__)
            salvo.SalvoSched.sendWire(desk, __Msg_Desk_.CloseUp("end of day"), __PROTO_Desk_, __Codec___Msg_Desk__)
            salvo.SalvoSched.awaitReply(__wid_) as String
        }
        salvo.std.core.console.Str_println(__handle__2_, "4. second waiter got: ${second}")
        salvo.SalvoSched.awaitReply(__wid_) as String
    }
    salvo.std.core.console.Str_println(__handle__2_, "4. first waiter got: ${first}")
    val fragile: Int = kotlin.run { val __h_ = Breaking(); val __a_ = salvo.SalvoSched.spawn(workers, __h_.__mailboxCapacity_, __Actor_Breaking_(__h_), __Actor_Breaking_.__DECODE_); __a_ }
    val exit: salvo.std.core.actor.Exit = kotlin.run {
        val (gone, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.core.actor.__Codec_Exit_) })
        salvo.std.core.actor.watch(fragile, gone)
        salvo.SalvoSched.sendWire(fragile, __Msg_Fragile_.Crash(), __PROTO_Fragile_, __Codec___Msg_Fragile__)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.std.core.actor.Exit
    }
    salvo.std.core.console.Str_println(__handle__2_, "5. it died with a reason: ${(salvo.std.core.string.sizePlatform_(exit.reason) > 0)}")
    salvo.SalvoSched.sendWire(fragile, __Msg_Fragile_.Crash(), __PROTO_Fragile_, __Codec___Msg_Fragile__)
    val __use__3_: Counting = Counting()
    val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__4_: Counter = __Mon_Counter_(__use__3_, __lock___use__3__)
    __handle__4_.bump(4)
    __handle__4_.bump(5)
    val inline: Int = kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) })
        __handle__4_.total(out)
        salvo.SalvoSched.awaitReply(__wid_) as Int
    }
    salvo.std.core.console.Str_println(__handle__2_, "6. inline total is ${inline}")
    val solo: Int = salvo.std.core.actor.pool(1)
    val mine: Int = kotlin.run { val __h_ = Counting(); val __a_ = salvo.SalvoSched.spawn(solo, __h_.__mailboxCapacity_, __Actor_Counting_(__h_), __Actor_Counting_.__DECODE_); __a_ }
    salvo.SalvoSched.sendWire(mine, __Msg_Counter_.Bump(6), __PROTO_Counter_, __Codec___Msg_Counter__)
    val local: Int = kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) })
        salvo.SalvoSched.sendWire(mine, __Msg_Counter_.Total(out), __PROTO_Counter_, __Codec___Msg_Counter__)
        salvo.SalvoSched.awaitReply(__wid_) as Int
    }
    salvo.std.core.console.Str_println(__handle__2_, "7. the solo pool's own actor totalled ${local}")
    val line8: String = kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
        salvo.main.reportLine(mine, "the counter", out)
        salvo.SalvoSched.awaitReply(__wid_) as String
    }
    salvo.std.core.console.Str_println(__handle__2_, "8. ${line8}")
    salvo.std.core.console.Str_println(__handle__2_, "done")
}


sealed class __Msg_Counter_ {
    class Bump(val n: Int) : __Msg_Counter_()
    class Total(val out: salvo.SalvoReply) : __Msg_Counter_()
}

object __Codec___Msg_Counter__ : salvo.WireCodec<__Msg_Counter_> {
    override fun enc(v: __Msg_Counter_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Counter_.Bump -> { salvo.StrCodec.enc("bump", out); salvo.IntCodec.enc(v.n, out) }
            is __Msg_Counter_.Total -> { salvo.StrCodec.enc("total", out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Counter_ = when (salvo.StrCodec.dec(inp)) {
            "bump" -> __Msg_Counter_.Bump(salvo.IntCodec.dec(inp))
            "total" -> __Msg_Counter_.Total(salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Counter_: String = "f39d50f9ee8f9923"


sealed class __Msg_Ledger_ {
    class Report(val label: String, val out: salvo.SalvoReply) : __Msg_Ledger_()
    class Reported(val label: String, val out: salvo.SalvoReply, val total: Int) : __Msg_Ledger_()
}

object __Codec___Msg_Ledger__ : salvo.WireCodec<__Msg_Ledger_> {
    override fun enc(v: __Msg_Ledger_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Ledger_.Report -> { salvo.StrCodec.enc("report", out); salvo.StrCodec.enc(v.label, out); salvo.ReplyCodec.enc(v.out, out) }
            is __Msg_Ledger_.Reported -> { salvo.StrCodec.enc("reported", out); salvo.StrCodec.enc(v.label, out); salvo.ReplyCodec.enc(v.out, out); salvo.IntCodec.enc(v.total, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Ledger_ = when (salvo.StrCodec.dec(inp)) {
            "report" -> __Msg_Ledger_.Report(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp))
            "reported" -> __Msg_Ledger_.Reported(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp), salvo.IntCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Ledger_: String = "4a99401c8b66babf"


sealed class __Msg_Desk_ {
    class Ticket(val out: salvo.SalvoReply) : __Msg_Desk_()
    class Serve(val name: String) : __Msg_Desk_()
    class CloseUp(val reason: String) : __Msg_Desk_()
}

object __Codec___Msg_Desk__ : salvo.WireCodec<__Msg_Desk_> {
    override fun enc(v: __Msg_Desk_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Desk_.Ticket -> { salvo.StrCodec.enc("ticket", out); salvo.ReplyCodec.enc(v.out, out) }
            is __Msg_Desk_.Serve -> { salvo.StrCodec.enc("serve", out); salvo.StrCodec.enc(v.name, out) }
            is __Msg_Desk_.CloseUp -> { salvo.StrCodec.enc("close_up", out); salvo.StrCodec.enc(v.reason, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Desk_ = when (salvo.StrCodec.dec(inp)) {
            "ticket" -> __Msg_Desk_.Ticket(salvo.ReplyCodec.dec(inp))
            "serve" -> __Msg_Desk_.Serve(salvo.StrCodec.dec(inp))
            "close_up" -> __Msg_Desk_.CloseUp(salvo.StrCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Desk_: String = "10d96e788a117a71"


sealed class __Msg_Fragile_ {
    class Crash() : __Msg_Fragile_()
}

object __Codec___Msg_Fragile__ : salvo.WireCodec<__Msg_Fragile_> {
    override fun enc(v: __Msg_Fragile_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Fragile_.Crash -> { salvo.StrCodec.enc("crash", out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Fragile_ = when (salvo.StrCodec.dec(inp)) {
            "crash" -> __Msg_Fragile_.Crash()
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Fragile_: String = "a8c912bc262644a0"


sealed class __Cont_Counting_ {
    class Bump() : __Cont_Counting_()
    class Total() : __Cont_Counting_()
}


sealed class __Cont_Bookkeeping_ {
    class Report(val label: String) : __Cont_Bookkeeping_()
    class Reported(val label: String, val out: salvo.SalvoReply) : __Cont_Bookkeeping_()
}


sealed class __Cont_Desking_ {
    class Ticket() : __Cont_Desking_()
    class Serve() : __Cont_Desking_()
    class CloseUp() : __Cont_Desking_()
}


sealed class __Cont_Breaking_ {
}

class __Stub_Counter_(private val addr_: Int) : Counter {
    override fun bump(n: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Counter_.Bump(n), __PROTO_Counter_, __Codec___Msg_Counter__)
    }
    override fun total(out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Counter_.Total(out), __PROTO_Counter_, __Codec___Msg_Counter__)
    }
}

class __Stub_Ledger_(private val addr_: Int) : Ledger {
    override fun report(label: String, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Ledger_.Report(label, out), __PROTO_Ledger_, __Codec___Msg_Ledger__)
    }
    override fun reported(label: String, out: salvo.SalvoReply, total: Int) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Ledger_.Reported(label, out, total), __PROTO_Ledger_, __Codec___Msg_Ledger__)
    }
}

class __Stub_Desk_(private val addr_: Int) : Desk {
    override fun ticket(out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Desk_.Ticket(out), __PROTO_Desk_, __Codec___Msg_Desk__)
    }
    override fun serve(name: String) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Desk_.Serve(name), __PROTO_Desk_, __Codec___Msg_Desk__)
    }
    override fun closeUp(reason: String) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Desk_.CloseUp(reason), __PROTO_Desk_, __Codec___Msg_Desk__)
    }
}

class __Stub_Fragile_(private val addr_: Int) : Fragile {
    override fun crash() {
        salvo.SalvoSched.sendWire(addr_, __Msg_Fragile_.Crash(), __PROTO_Fragile_, __Codec___Msg_Fragile__)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Counting_Counter_(__handler_: Counting, __msg_: __Msg_Counter_) {
    when {
        (__msg_ is __Msg_Counter_.Bump) -> {
            val n = (__msg_ as __Msg_Counter_.Bump).n
            __handler_.bump(n)
        }
        (__msg_ is __Msg_Counter_.Total) -> {
            val out = (__msg_ as __Msg_Counter_.Total).out
            __handler_.total(out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Bookkeeping_Ledger_(__handler_: Bookkeeping, __msg_: __Msg_Ledger_) {
    when {
        (__msg_ is __Msg_Ledger_.Report) -> {
            val label = (__msg_ as __Msg_Ledger_.Report).label
            val out = (__msg_ as __Msg_Ledger_.Report).out
            __handler_.report(label, out)
        }
        (__msg_ is __Msg_Ledger_.Reported) -> {
            val label = (__msg_ as __Msg_Ledger_.Reported).label
            val out = (__msg_ as __Msg_Ledger_.Reported).out
            val total = (__msg_ as __Msg_Ledger_.Reported).total
            __handler_.reported(label, out, total)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Desking_Desk_(__handler_: Desking, __msg_: __Msg_Desk_) {
    when {
        (__msg_ is __Msg_Desk_.Ticket) -> {
            val out = (__msg_ as __Msg_Desk_.Ticket).out
            __handler_.ticket(out)
        }
        (__msg_ is __Msg_Desk_.Serve) -> {
            val name = (__msg_ as __Msg_Desk_.Serve).name
            __handler_.serve(name)
        }
        (__msg_ is __Msg_Desk_.CloseUp) -> {
            val reason = (__msg_ as __Msg_Desk_.CloseUp).reason
            __handler_.closeUp(reason)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

fun __dispatch_Breaking_Fragile_(__handler_: Breaking, __msg_: __Msg_Fragile_) {
    when {
        (__msg_ is __Msg_Fragile_.Crash) -> {
            __handler_.crash()
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

