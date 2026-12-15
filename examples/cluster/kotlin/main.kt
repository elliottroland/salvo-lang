package salvo.main

interface Sequencer {
    fun next(out: salvo.SalvoReply)
    interface Message
    data class Next(
        val out: salvo.SalvoReply,
    ) : Message
}

object __Codec_Sequencer_Next_ : salvo.WireCodec<Sequencer.Next> {
    override fun enc(v: Sequencer.Next, out: salvo.WireOut) {
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Sequencer.Next = Sequencer.Next(salvo.ReplyCodec.dec(inp))
}

class __Mon_Sequencer_(
    private val inner: Sequencer,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Sequencer {
    override fun next(out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.next(out) } finally { lock.unlock() }
    }
}

interface Inventory {
    fun reserve(sku: String, qty: Int, out: salvo.SalvoReply)
    interface Message
    data class Reserve(
        val sku: String,
        val qty: Int,
        val out: salvo.SalvoReply,
    ) : Message
}

object __Codec_Inventory_Reserve_ : salvo.WireCodec<Inventory.Reserve> {
    override fun enc(v: Inventory.Reserve, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.sku, out)
        salvo.IntCodec.enc(v.qty, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Inventory.Reserve = Inventory.Reserve(salvo.StrCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.ReplyCodec.dec(inp))
}

class __Mon_Inventory_(
    private val inner: Inventory,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Inventory {
    override fun reserve(sku: String, qty: Int, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.reserve(sku, qty, out) } finally { lock.unlock() }
    }
}

fun key(m: Inventory.Reserve): Long? {
    return salvo.SalvoSched.keyHash(salvo.salvoEncode(m.sku, salvo.StrCodec).toByteArray())
}

interface Search {
    fun query(word: String, out: salvo.SalvoReply)
    interface Message
    data class Query(
        val word: String,
        val out: salvo.SalvoReply,
    ) : Message
}

object __Codec_Search_Query_ : salvo.WireCodec<Search.Query> {
    override fun enc(v: Search.Query, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.word, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Search.Query = Search.Query(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp))
}

class __Mon_Search_(
    private val inner: Search,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Search {
    override fun query(word: String, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.query(word, out) } finally { lock.unlock() }
    }
}

interface Lookup {
    fun lookup(key: String, out: salvo.SalvoReply)
    interface Message
    data class Lookup(
        val key: String,
        val out: salvo.SalvoReply,
    ) : Message
}

object __Codec_Lookup_Lookup_ : salvo.WireCodec<Lookup.Lookup> {
    override fun enc(v: Lookup.Lookup, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.key, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Lookup.Lookup = Lookup.Lookup(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp))
}

class __Mon_Lookup_(
    private val inner: Lookup,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Lookup {
    override fun lookup(key: String, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.lookup(key, out) } finally { lock.unlock() }
    }
}

class Sequencing(private val who: String) : Sequencer {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Sequencing_> = kotlin.collections.mutableMapOf()
    var n: Int = 0
    override fun next(out: salvo.SalvoReply) {
        n = (n + 1)
        salvo.SalvoSched.replyWire(out, "${who}#${n}", salvo.StrCodec)
    }
}

class __Actor_Sequencing_(private val handler: Sequencing) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Sequencing_Sequencer_(handler, msg as __Msg_Sequencer_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Sequencing_.Next -> handler.next(value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Sequencing_.Next -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Sequencer_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Sequencer__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class Stocking(private val shard: String) : Inventory {
    val __mailboxCapacity_: Int = 32
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Stocking_> = kotlin.collections.mutableMapOf()
    var served: Int = 0
    override fun reserve(sku: String, qty: Int, out: salvo.SalvoReply) {
        served = (served + qty)
        salvo.SalvoSched.replyWire(out, "${shard}:${served}", salvo.StrCodec)
    }
}

class __Actor_Stocking_(private val handler: Stocking) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Stocking_Inventory_(handler, msg as __Msg_Inventory_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Stocking_.Reserve -> handler.reserve(c.sku, c.qty, value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Stocking_.Reserve -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Inventory_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Inventory__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class Indexing(private val words: List<String>) : Search {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Indexing_> = kotlin.collections.mutableMapOf()
    override fun query(word: String, out: salvo.SalvoReply) {
        var n: Int = 0
        for (w in salvo.platform.std.core.list.each(words)) {
            if (((w) == (word))) {
                n = (n + 1)
            }
        }
        salvo.SalvoSched.replyWire(out, n, salvo.IntCodec)
    }
}

class __Actor_Indexing_(private val handler: Indexing) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Indexing_Search_(handler, msg as __Msg_Search_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Indexing_.Query -> handler.query(c.word, value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Indexing_.Query -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Search_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Search__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class Looking(private val who: String) : Lookup {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Looking_> = kotlin.collections.mutableMapOf()
    override fun lookup(key: String, out: salvo.SalvoReply) {
        salvo.SalvoSched.replyWire(out, "${key} from ${who}", salvo.StrCodec)
    }
}

class __Actor_Looking_(private val handler: Looking) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Looking_Lookup_(handler, msg as __Msg_Lookup_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Looking_.Lookup -> handler.lookup(c.key, value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Looking_.Lookup -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Lookup_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Lookup__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class SlowLooking(private val who: String, private val timer: Int) : Lookup {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_SlowLooking_> = kotlin.collections.mutableMapOf()
    override fun lookup(key: String, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(timer, salvo.std.time.__Msg_Timer_.After(salvo.std.time.millis(150L), kotlin.run { val (__r_, __s_) = salvo.SalvoSched.mint(__addr_!!); __parked_[__s_] = __Cont_SlowLooking_.Answer(key, out); __r_ }), salvo.std.time.__PROTO_Timer_, salvo.std.time.__Codec___Msg_Timer__)
    }
    fun answer(key: String, out: salvo.SalvoReply, fired: salvo.std.time.Fired) {
        salvo.SalvoSched.replyWire(out, "${key} from ${who}", salvo.StrCodec)
    }
}

class __Actor_SlowLooking_(private val handler: SlowLooking) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        when (msg) {
            is __Msg_Lookup_ -> salvo.main.__dispatch_SlowLooking_Lookup_(handler, msg)
            is __Priv_SlowLooking_ -> salvo.main.__dispatch_priv_SlowLooking_(handler, msg)
            else -> kotlin.error("a message of one of this actor's protocols")
        }
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_SlowLooking_.Lookup -> handler.lookup(c.key, value as salvo.SalvoReply)
            is __Cont_SlowLooking_.Answer -> handler.answer(c.key, c.out, value as salvo.std.time.Fired)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_SlowLooking_.Lookup -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_SlowLooking_.Answer -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.time.__Codec_Fired_) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Lookup_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Lookup__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class Scattering(private val group: Int, private val gather: Int) : Search {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Scattering_> = kotlin.collections.mutableMapOf()
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun query(word: String, out: salvo.SalvoReply) {
        val members: List<Int> = kotlin.run {
            val (ms, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ListCodec(salvo.EffCodec)) })
            salvo.SalvoSched.sendWire(group, salvo.std.net.__Msg_ActorGroup_.Members(ms), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__)
            salvo.SalvoSched.awaitReply(__wid_) as List<Int>
        }
        salvo.SalvoSched.sendWire(gather, __Msg_Gather_.Scatter(word, members, out), __PROTO_Gather_, __Codec___Msg_Gather__)
    }
}

class __Actor_Scattering_(private val handler: Scattering) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Scattering_Search_(handler, msg as __Msg_Search_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Scattering_.Query -> handler.query(c.word, value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Scattering_.Query -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Search_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Search__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

interface Gather {
    fun scatter(word: String, members: List<Int>, out: salvo.SalvoReply)
    interface Message
    data class Scatter(
        val word: String,
        val members: List<Int>,
        val out: salvo.SalvoReply,
    ) : Message
}

object __Codec_Gather_Scatter_ : salvo.WireCodec<Gather.Scatter> {
    override fun enc(v: Gather.Scatter, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.word, out)
        salvo.ListCodec(salvo.EffCodec).enc(v.members, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Gather.Scatter = Gather.Scatter(salvo.StrCodec.dec(inp), salvo.ListCodec(salvo.EffCodec).dec(inp), salvo.ReplyCodec.dec(inp))
}

class __Mon_Gather_(
    private val inner: Gather,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Gather {
    override fun scatter(word: String, members: List<Int>, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.scatter(word, members, out) } finally { lock.unlock() }
    }
}

class Gathering : Gather {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Gathering_> = kotlin.collections.mutableMapOf()
    var pending: salvo.platform.std.core.deque.MutDeque<salvo.SalvoReply> = salvo.std.core.deque.mutDequeOf()
    var left: Int = 0
    var total: Int = 0
    override fun scatter(word: String, members: List<Int>, out: salvo.SalvoReply) {
        salvo.std.core.deque.addLastPlatform_(pending, out)
        left = salvo.std.core.list.sizePlatform_(members)
        total = 0
        for (m in salvo.platform.std.core.list.each(members)) {
            salvo.SalvoSched.sendWire(m, __Msg_Search_.Query(word, kotlin.run { val (__r_, __s_) = salvo.SalvoSched.mint(__addr_!!); __parked_[__s_] = __Cont_Gathering_.Partial(); __r_ }), __PROTO_Search_, __Codec___Msg_Search__)
        }
    }
    fun partial(n: Int) {
        total = (total + n)
        left = (left - 1)
        if ((left == 0)) {
            val out: salvo.SalvoReply? = salvo.std.core.deque.removeFirstPlatform_(pending)
            when {
                (out != null) -> {
                    val out__1_: salvo.SalvoReply = out!!
                    salvo.SalvoSched.replyWire(out__1_, total, salvo.IntCodec)
                }
                (out == null) -> {
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:148:13"))
                }
            }
        }
    }
}

class __Actor_Gathering_(private val handler: Gathering) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        when (msg) {
            is __Msg_Gather_ -> salvo.main.__dispatch_Gathering_Gather_(handler, msg)
            is __Priv_Gathering_ -> salvo.main.__dispatch_priv_Gathering_(handler, msg)
            else -> kotlin.error("a message of one of this actor's protocols")
        }
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Gathering_.Scatter -> handler.scatter(c.word, c.members, value as salvo.SalvoReply)
            is __Cont_Gathering_.Partial -> handler.partial(value as Int)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Gathering_.Scatter -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_Gathering_.Partial -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Gather_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Gather__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class Hedging(private val group: Int, private val racer: Int) : Lookup {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Hedging_> = kotlin.collections.mutableMapOf()
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun lookup(key: String, out: salvo.SalvoReply) {
        val members: List<Int> = kotlin.run {
            val (ms, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ListCodec(salvo.EffCodec)) })
            salvo.SalvoSched.sendWire(group, salvo.std.net.__Msg_ActorGroup_.Members(ms), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__)
            salvo.SalvoSched.awaitReply(__wid_) as List<Int>
        }
        salvo.SalvoSched.sendWire(racer, __Msg_Race_.Race(key, members, out), __PROTO_Race_, __Codec___Msg_Race__)
    }
}

class __Actor_Hedging_(private val handler: Hedging) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Hedging_Lookup_(handler, msg as __Msg_Lookup_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Hedging_.Lookup -> handler.lookup(c.key, value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Hedging_.Lookup -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Lookup_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Lookup__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

interface Race {
    fun race(key: String, members: List<Int>, out: salvo.SalvoReply)
    interface Message
    data class Race(
        val key: String,
        val members: List<Int>,
        val out: salvo.SalvoReply,
    ) : Message
}

object __Codec_Race_Race_ : salvo.WireCodec<Race.Race> {
    override fun enc(v: Race.Race, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.key, out)
        salvo.ListCodec(salvo.EffCodec).enc(v.members, out)
        salvo.ReplyCodec.enc(v.out, out)
    }
    override fun dec(inp: salvo.WireIn): Race.Race = Race.Race(salvo.StrCodec.dec(inp), salvo.ListCodec(salvo.EffCodec).dec(inp), salvo.ReplyCodec.dec(inp))
}

class __Mon_Race_(
    private val inner: Race,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Race {
    override fun race(key: String, members: List<Int>, out: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.race(key, members, out) } finally { lock.unlock() }
    }
}

class Racing : Race {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Racing_> = kotlin.collections.mutableMapOf()
    var pending: salvo.platform.std.core.deque.MutDeque<salvo.SalvoReply> = salvo.std.core.deque.mutDequeOf()
    override fun race(key: String, members: List<Int>, out: salvo.SalvoReply) {
        salvo.std.core.deque.addLastPlatform_(pending, out)
        for (m in salvo.platform.std.core.list.each(members)) {
            salvo.SalvoSched.sendWire(m, __Msg_Lookup_.Lookup(key, kotlin.run { val (__r_, __s_) = salvo.SalvoSched.mint(__addr_!!); __parked_[__s_] = __Cont_Racing_.First(); __r_ }), __PROTO_Lookup_, __Codec___Msg_Lookup__)
        }
    }
    fun first(answer: String) {
        val out: salvo.SalvoReply? = salvo.std.core.deque.removeFirstPlatform_(pending)
        when {
            (out != null) -> {
                val out__1_: salvo.SalvoReply = out!!
                salvo.SalvoSched.replyWire(out__1_, answer, salvo.StrCodec)
            }
            (out == null) -> {
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:188:9"))
            }
        }
    }
}

class __Actor_Racing_(private val handler: Racing) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        when (msg) {
            is __Msg_Race_ -> salvo.main.__dispatch_Racing_Race_(handler, msg)
            is __Priv_Racing_ -> salvo.main.__dispatch_priv_Racing_(handler, msg)
            else -> kotlin.error("a message of one of this actor's protocols")
        }
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Racing_.Race -> handler.race(c.key, c.members, value as salvo.SalvoReply)
            is __Cont_Racing_.First -> handler.first(value as String)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Racing_.Race -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_Racing_.First -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Race_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Race__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class LastHost(private val nodes: Int, private val me: salvo.std.net.NodeEndpoint) : salvo.std.net.Leader {
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun leader(): salvo.std.net.NodeId? {
        val peers: List<salvo.std.net.Node> = kotlin.run {
            val (out, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ListCodec(salvo.std.net.__Codec_Node_)) })
            salvo.SalvoSched.sendWire(nodes, salvo.std.net.__Msg_NodeGroup_.Members(out), salvo.std.net.__PROTO_NodeGroup_, salvo.std.net.__Codec___Msg_NodeGroup__)
            salvo.SalvoSched.awaitReply(__wid_) as List<salvo.std.net.Node>
        }
        var bestHost: String = me.host
        var best: salvo.std.net.NodeId = salvo.std.net.thisNode()
        for (n in salvo.platform.std.core.list.each(peers)) {
            if ((salvo.__salvoCompare_(n.at.host, bestHost) > 0)) {
                bestHost = n.at.host
                best = n.id
            }
        }
        return best
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun freshId(sequencer_: Sequencer): String {
    return kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
        sequencer_.next(out)
        salvo.SalvoSched.awaitReply(__wid_) as String
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun checkout(inventory_: Inventory, console_: salvo.std.core.console.Console, skus: List<String>) {
    val shards: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (sku in salvo.platform.std.core.list.each(skus)) {
        val answer: String = kotlin.run {
            val (out, __wid_) = salvo.SalvoSched.waiter()
            salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
            inventory_.reserve(sku, 1, out)
            salvo.SalvoSched.awaitReply(__wid_) as String
        }
        val parts: salvo.platform.std.core.list.MutList<String> = salvo.std.core.string.splitPlatform_(answer, ":")
        salvo.std.core.list.addPlatform_(shards, kotlin.run {
            val __pick1_: String? = salvo.std.core.list.getPlatform_(parts, 0)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: String = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:247:43")
                }
            }
        })
        salvo.std.core.console.println__Str_(console_, "  ${sku}: ${kotlin.run {
            val __pick2_: String? = salvo.std.core.list.getPlatform_(parts, 1)
            when {
                (__pick2_ != null) -> {
                    val __pick2__2_: String = __pick2_!!
                    __pick2__2_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:248:47")
                }
            }
        }} reserved on its shard so far")
    }
    salvo.std.core.console.println__Str_(console_, "  apple and apple on one shard: ${((kotlin.run {
        val __pick3_: String? = salvo.std.core.list.getPlatform_(shards, 0)
        when {
            (__pick3_ != null) -> {
                val __pick3__3_: String = __pick3_!!
                __pick3__3_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:250:69")
            }
        }
    }) == (kotlin.run {
        val __pick4_: String? = salvo.std.core.list.getPlatform_(shards, 2)
        when {
            (__pick4_ != null) -> {
                val __pick4__4_: String = __pick4_!!
                __pick4__4_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:250:103")
            }
        }
    }))}")
    salvo.std.core.console.println__Str_(console_, "  apple and fig on one shard: ${((kotlin.run {
        val __pick5_: String? = salvo.std.core.list.getPlatform_(shards, 0)
        when {
            (__pick5_ != null) -> {
                val __pick5__5_: String = __pick5_!!
                __pick5__5_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:251:67")
            }
        }
    }) == (kotlin.run {
        val __pick6_: String? = salvo.std.core.list.getPlatform_(shards, 3)
        when {
            (__pick6_ != null) -> {
                val __pick6__6_: String = __pick6_!!
                __pick6__6_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:251:101")
            }
        }
    }))}")
    salvo.std.core.console.println__Str_(console_, "  apple and pear on one shard: ${((kotlin.run {
        val __pick7_: String? = salvo.std.core.list.getPlatform_(shards, 0)
        when {
            (__pick7_ != null) -> {
                val __pick7__7_: String = __pick7_!!
                __pick7__7_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:252:68")
            }
        }
    }) == (kotlin.run {
        val __pick8_: String? = salvo.std.core.list.getPlatform_(shards, 1)
        when {
            (__pick8_ != null) -> {
                val __pick8__8_: String = __pick8_!!
                __pick8__8_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:252:102")
            }
        }
    }))}")
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun count(search_: Search, word: String): Int {
    return kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.IntCodec) })
        search_.query(word, out)
        salvo.SalvoSched.awaitReply(__wid_) as Int
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun find(lookup_: Lookup, key: String): String {
    return kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.StrCodec) })
        lookup_.lookup(key, out)
        salvo.SalvoSched.awaitReply(__wid_) as String
    }
}

fun twoIds(leader_: salvo.std.net.Leader, console_: salvo.std.core.console.Console, seq: Int) {
    val __use__1_: Elected__Sequencer_ = Elected__Sequencer_(group = seq, config = salvo.std.net.defaultRouteConfig(), leader_)
    val __lock___use__1__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__2_: Sequencer = __Mon_Sequencer_(__use__1_, __lock___use__1__)
    salvo.std.core.console.println__Str_(console_, "  ${salvo.main.freshId(__handle__2_)} ${salvo.main.freshId(__handle__2_)}")
}

fun shop(console_: salvo.std.core.console.Console, stock: Int) {
    val __use__1_: Sharded__Inventory_ = Sharded__Inventory_(group = stock, config = salvo.std.net.defaultRouteConfig(), key = ::key)
    val __lock___use__1__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__2_: Inventory = __Mon_Inventory_(__use__1_, __lock___use__1__)
    salvo.main.checkout(__handle__2_, console_, salvo.std.core.list.List__T_TArray_("apple", mutableListOf<String>("pear", "apple", "fig", "pear")))
}

interface Boot {
    fun boot(done: salvo.SalvoReply)
    fun stop(done: salvo.SalvoReply)
    interface Message
    data class Boot(
        val done: salvo.SalvoReply,
    ) : Message
    data class Stop(
        val done: salvo.SalvoReply,
    ) : Message
}

object __Codec_Boot_Boot_ : salvo.WireCodec<Boot.Boot> {
    override fun enc(v: Boot.Boot, out: salvo.WireOut) {
        salvo.ReplyCodec.enc(v.done, out)
    }
    override fun dec(inp: salvo.WireIn): Boot.Boot = Boot.Boot(salvo.ReplyCodec.dec(inp))
}

object __Codec_Boot_Stop_ : salvo.WireCodec<Boot.Stop> {
    override fun enc(v: Boot.Stop, out: salvo.WireOut) {
        salvo.ReplyCodec.enc(v.done, out)
    }
    override fun dec(inp: salvo.WireIn): Boot.Stop = Boot.Stop(salvo.ReplyCodec.dec(inp))
}

class __Mon_Boot_(
    private val inner: Boot,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Boot {
    override fun boot(done: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.boot(done) } finally { lock.unlock() }
    }
    override fun stop(done: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.stop(done) } finally { lock.unlock() }
    }
}

class Booting(private val at: salvo.std.net.NodeEndpoint, private val all: List<salvo.std.net.NodeEndpoint>, private val net: Int, private val __dep0_: salvo.std.net.Transport) : Boot {
    val __mailboxCapacity_: Int = 2
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Booting_> = kotlin.collections.mutableMapOf()
    var nodes: Int? = null
    override fun boot(done: salvo.SalvoReply) {
        val p: Int = salvo.std.core.actor.pool(1)
        val group: Int = kotlin.run { val __h_ = salvo.std.net.StaticNodeGroup(name = "cluster", all = all, __dep0_); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, salvo.std.net.__Actor_StaticNodeGroup_(__h_), salvo.std.net.__Actor_StaticNodeGroup_.__DECODE_); salvo.SalvoSched.send(__a_, salvo.std.net.__Priv_StaticNodeGroup_.Init); __a_ }
        nodes = group
        val seq: Int = salvo.std.net.actorGroup__Eff_(group, {  -> salvo.std.net.Protocol("Sequencer", __PROTO_Sequencer_) })
        val mine: Int = kotlin.run { val __h_ = Sequencing(who = "b"); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Sequencing_(__h_), __Actor_Sequencing_.__DECODE_); salvo.SalvoSched.sendWire(seq, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
        val stock: Int = salvo.std.net.actorGroup__Eff_(group, {  -> salvo.std.net.Protocol("Inventory", __PROTO_Inventory_) })
        kotlin.run { val __h_ = Stocking(shard = "shard-b"); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Stocking_(__h_), __Actor_Stocking_.__DECODE_); salvo.SalvoSched.sendWire(stock, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
        val index: Int = salvo.std.net.actorGroup__Eff_(group, {  -> salvo.std.net.Protocol("Search", __PROTO_Search_) })
        kotlin.run { val __h_ = Indexing(words = salvo.std.core.list.List__T_TArray_("salvo", mutableListOf<String>("actors", "salvo", "nodes"))); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Indexing_(__h_), __Actor_Indexing_.__DECODE_); salvo.SalvoSched.sendWire(index, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
        val looks: Int = salvo.std.net.actorGroup__Eff_(group, {  -> salvo.std.net.Protocol("Lookup", __PROTO_Lookup_) })
        val timer: Int = kotlin.run { val __h_ = salvo.std.time.DefaultTimer(); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, salvo.std.time.__Actor_DefaultTimer_(__h_), salvo.std.time.__Actor_DefaultTimer_.__DECODE_); __a_ }
        kotlin.run { val __h_ = SlowLooking(who = "b (slow)", timer = timer); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_SlowLooking_(__h_), __Actor_SlowLooking_.__DECODE_); salvo.SalvoSched.sendWire(looks, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
        salvo.SalvoSched.replyWire(done, mine, salvo.EffCodec)
    }
    override fun stop(done: salvo.SalvoReply) {
        val group: Int? = nodes
        if (!((group == null))) {
            val group__1_: Int = group!!
            salvo.SalvoSched.sendWire(group__1_, salvo.std.net.__Msg_NodeGroup_.Leave(), salvo.std.net.__PROTO_NodeGroup_, salvo.std.net.__Codec___Msg_NodeGroup__)
        }
        salvo.SalvoSched.replyWire(done, true, salvo.BoolCodec)
    }
}

class __Actor_Booting_(private val handler: Booting) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Booting_Boot_(handler, msg as __Msg_Boot_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Booting_.Boot -> handler.boot(value as salvo.SalvoReply)
            is __Cont_Booting_.Stop -> handler.stop(value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Booting_.Boot -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            is __Cont_Booting_.Stop -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Boot_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Boot__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun settle(timer: Int) {
    val _f: salvo.std.time.Fired = kotlin.run {
        val (f, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.time.__Codec_Fired_) })
        salvo.SalvoSched.sendWire(timer, salvo.std.time.__Msg_Timer_.After(salvo.std.time.millis(400L), f), salvo.std.time.__PROTO_Timer_, salvo.std.time.__Codec___Msg_Timer__)
        salvo.SalvoSched.awaitReply(__wid_) as salvo.std.time.Fired
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    salvo.SalvoSched.setProtocols(kotlin.collections.listOf(kotlin.Pair("ActorGroup", salvo.std.net.__PROTO_ActorGroup_), kotlin.Pair("ActorGroupWatcher", salvo.std.net.__PROTO_ActorGroupWatcher_), kotlin.Pair("Boot", salvo.main.__PROTO_Boot_), kotlin.Pair("Faults", salvo.std.core.actor.__PROTO_Faults_), kotlin.Pair("Gather", salvo.main.__PROTO_Gather_), kotlin.Pair("Inbound", salvo.std.net.__PROTO_Inbound_), kotlin.Pair("Inventory", salvo.main.__PROTO_Inventory_), kotlin.Pair("Lookup", salvo.main.__PROTO_Lookup_), kotlin.Pair("MemNet", salvo.std.net.__PROTO_MemNet_), kotlin.Pair("NodeGroup", salvo.std.net.__PROTO_NodeGroup_), kotlin.Pair("NodeGroupWatcher", salvo.std.net.__PROTO_NodeGroupWatcher_), kotlin.Pair("Outbound", salvo.std.net.__PROTO_Outbound_), kotlin.Pair("Race", salvo.main.__PROTO_Race_), kotlin.Pair("Search", salvo.main.__PROTO_Search_), kotlin.Pair("Sequencer", salvo.main.__PROTO_Sequencer_), kotlin.Pair("Timer", salvo.std.time.__PROTO_Timer_), kotlin.Pair("TimerCtl", salvo.std.time.__PROTO_TimerCtl_), kotlin.Pair("Wheel", salvo.std.runtime.timers.__PROTO_Wheel_)))
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val a: salvo.std.net.NodeEndpoint = salvo.std.net.NodeEndpoint(host = "a", port = 1)
    val b: salvo.std.net.NodeEndpoint = salvo.std.net.NodeEndpoint(host = "b", port = 1)
    val all: List<salvo.std.net.NodeEndpoint> = salvo.std.core.list.List__T_TArray_(a, mutableListOf<salvo.std.net.NodeEndpoint>(b))
    val network: Int = kotlin.run { val __h_ = salvo.std.net.MemNetwork(); val __a_ = salvo.SalvoSched.spawn(salvo.std.core.actor.pool(1), __h_.__mailboxCapacity_, salvo.std.net.__Actor_MemNetwork_(__h_), salvo.std.net.__Actor_MemNetwork_.__DECODE_); __a_ }
    val __use__3_: salvo.std.net.MemTransport = salvo.std.net.MemTransport(me = a, net = network)
    val __lock___use__3__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__4_: salvo.std.net.Transport = salvo.std.net.__Mon_Transport_(__use__3_, __lock___use__3__)
    val p: Int = salvo.std.core.actor.pool(2)
    val nodes: Int = kotlin.run { val __h_ = salvo.std.net.StaticNodeGroup(name = "cluster", all = all, __handle__4_); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, salvo.std.net.__Actor_StaticNodeGroup_(__h_), salvo.std.net.__Actor_StaticNodeGroup_.__DECODE_); salvo.SalvoSched.send(__a_, salvo.std.net.__Priv_StaticNodeGroup_.Init); __a_ }
    val seq: Int = salvo.std.net.actorGroup__Eff_(nodes, {  -> salvo.std.net.Protocol("Sequencer", __PROTO_Sequencer_) })
    kotlin.run { val __h_ = Sequencing(who = "a"); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Sequencing_(__h_), __Actor_Sequencing_.__DECODE_); salvo.SalvoSched.sendWire(seq, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
    val stock: Int = salvo.std.net.actorGroup__Eff_(nodes, {  -> salvo.std.net.Protocol("Inventory", __PROTO_Inventory_) })
    kotlin.run { val __h_ = Stocking(shard = "shard-a"); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Stocking_(__h_), __Actor_Stocking_.__DECODE_); salvo.SalvoSched.sendWire(stock, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
    val index: Int = salvo.std.net.actorGroup__Eff_(nodes, {  -> salvo.std.net.Protocol("Search", __PROTO_Search_) })
    kotlin.run { val __h_ = Indexing(words = salvo.std.core.list.List__T_TArray_("salvo", mutableListOf<String>("is", "salvo"))); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Indexing_(__h_), __Actor_Indexing_.__DECODE_); salvo.SalvoSched.sendWire(index, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
    val looks: Int = salvo.std.net.actorGroup__Eff_(nodes, {  -> salvo.std.net.Protocol("Lookup", __PROTO_Lookup_) })
    kotlin.run { val __h_ = Looking(who = "a"); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Looking_(__h_), __Actor_Looking_.__DECODE_); salvo.SalvoSched.sendWire(looks, salvo.std.net.__Msg_ActorGroup_.Join(__a_), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__); __a_ }
    val pb: Int = salvo.std.net.poolAt(salvo.std.net.newNode(), 1)
    val booter: Int = kotlin.run { val __h_ = Booting(at = b, all = all, net = network, salvo.std.net.__Mon_Transport_(salvo.std.net.MemTransport(me = b, net = network))); val __a_ = salvo.SalvoSched.spawn(pb, __h_.__mailboxCapacity_, __Actor_Booting_(__h_), __Actor_Booting_.__DECODE_); __a_ }
    val remoteSeq: Int = kotlin.run {
        val (done, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.EffCodec) })
        salvo.SalvoSched.sendWire(booter, __Msg_Boot_.Boot(done), __PROTO_Boot_, __Codec___Msg_Boot__)
        salvo.SalvoSched.awaitReply(__wid_) as Int
    }
    val timer: Int = kotlin.run { val __h_ = salvo.std.time.DefaultTimer(); val __a_ = salvo.SalvoSched.spawn(salvo.std.core.actor.pool(1), __h_.__mailboxCapacity_, salvo.std.time.__Actor_DefaultTimer_(__h_), salvo.std.time.__Actor_DefaultTimer_.__DECODE_); __a_ }
    salvo.main.settle(timer)
    val members: List<salvo.std.net.Node> = kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ListCodec(salvo.std.net.__Codec_Node_)) })
        salvo.SalvoSched.sendWire(nodes, salvo.std.net.__Msg_NodeGroup_.Members(out), salvo.std.net.__PROTO_NodeGroup_, salvo.std.net.__Codec___Msg_NodeGroup__)
        salvo.SalvoSched.awaitReply(__wid_) as List<salvo.std.net.Node>
    }
    salvo.std.core.console.println__Str_(__handle__2_, "nodes: ${(salvo.std.core.list.sizePlatform_(members) + 1)}, sequencers: ${salvo.std.core.list.sizePlatform_(kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ListCodec(salvo.EffCodec)) })
        salvo.SalvoSched.sendWire(seq, salvo.std.net.__Msg_ActorGroup_.Members(out), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__)
        salvo.SalvoSched.awaitReply(__wid_) as List<Int>
    })}")
    salvo.std.core.console.println__Str_(__handle__2_, "singleton (b's sequencer is remote: ${!(salvo.std.net.eq__NodeId_NodeId_(salvo.std.net.nodeOf(remoteSeq), salvo.std.net.thisNode()))}):")
    val __use__5_: LastHost = LastHost(nodes = nodes, me = a)
    val __lock___use__5__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__6_: salvo.std.net.Leader = salvo.std.net.__Mon_Leader_(__use__5_, __lock___use__5__)
    salvo.main.twoIds(__handle__6_, __handle__2_, seq)
    salvo.std.core.console.println__Str_(__handle__2_, "sharded:")
    salvo.main.shop(__handle__2_, stock)
    salvo.std.core.console.println__Str_(__handle__2_, "scatter:")
    val __use__7_: Scattering = Scattering(group = index, gather = kotlin.run { val __h_ = Gathering(); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Gathering_(__h_), __Actor_Gathering_.__DECODE_); __a_ })
    val __lock___use__7__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__8_: Search = __Mon_Search_(__use__7_, __lock___use__7__)
    salvo.std.core.console.println__Str_(__handle__2_, "  salvo: ${salvo.main.count(__handle__8_, "salvo")}, actors: ${salvo.main.count(__handle__8_, "actors")}, none: ${salvo.main.count(__handle__8_, "none")}")
    salvo.std.core.console.println__Str_(__handle__2_, "hedge:")
    val __use__9_: Hedging = Hedging(group = looks, racer = kotlin.run { val __h_ = Racing(); val __a_ = salvo.SalvoSched.spawn(p, __h_.__mailboxCapacity_, __Actor_Racing_(__h_), __Actor_Racing_.__DECODE_); __a_ })
    val __lock___use__9__ = java.util.concurrent.locks.ReentrantLock()
    val __handle__10_: Lookup = __Mon_Lookup_(__use__9_, __lock___use__9__)
    salvo.std.core.console.println__Str_(__handle__2_, "  ${salvo.main.find(__handle__10_, "k1")}")
    val _stopped: Boolean = kotlin.run {
        val (done, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.BoolCodec) })
        salvo.SalvoSched.sendWire(booter, __Msg_Boot_.Stop(done), __PROTO_Boot_, __Codec___Msg_Boot__)
        salvo.SalvoSched.awaitReply(__wid_) as Boolean
    }
    salvo.main.settle(timer)
    salvo.std.core.console.println__Str_(__handle__2_, "after b left:")
    salvo.std.core.console.println__Str_(__handle__2_, "  sequencers: ${salvo.std.core.list.sizePlatform_(kotlin.run {
        val (out, __wid_) = salvo.SalvoSched.waiter()
        salvo.SalvoSched.waiterDecoder(__wid_, { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ListCodec(salvo.EffCodec)) })
        salvo.SalvoSched.sendWire(seq, salvo.std.net.__Msg_ActorGroup_.Members(out), salvo.std.net.__PROTO_ActorGroup_, salvo.std.net.__Codec___Msg_ActorGroup__)
        salvo.SalvoSched.awaitReply(__wid_) as List<Int>
    })}")
    salvo.main.twoIds(__handle__6_, __handle__2_, seq)
}

class Elected__Sequencer_(private val group: Int, private val config: salvo.std.net.RouteConfig, private val __dep0_: salvo.std.net.Leader) : Sequencer {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Elected__Sequencer__> = kotlin.collections.mutableMapOf()
    var seen: Long = (-1L)
    var chosen: Int? = null
    override fun next(__msg_p0_: salvo.SalvoReply) {
        val m: Sequencer.Next = Sequencer.Next(out = __msg_p0_)
        var wait: salvo.std.time.Duration = config.firstWait
        while (true) {
            val view: salvo.std.net.RouteView = salvo.std.net.routeView(group)
            if ((view.version != seen)) {
                chosen = salvo.std.net.onLeader(__dep0_, view)
                seen = view.version
            }
            val to: Int? = chosen
            if (!((to == null))) {
                val to__1_: Int = to!!
                val __fwd_to__m1_: Int = to__1_
                val __fwd_msg__m2_: Sequencer.Next = m
                salvo.SalvoSched.sendWire(__fwd_to__m1_, __Msg_Sequencer_.Next(__fwd_msg__m2_.out), __PROTO_Sequencer_, __Codec___Msg_Sequencer__)
                return
            }
            wait = salvo.std.net.routeWait(group, view, wait, config)
        }
        throw AssertionError("salvo: unreachable at std.net:1893:9")
    }
}

class __Actor_Elected__Sequencer__(private val handler: Elected__Sequencer_) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Elected__Sequencer__Sequencer_(handler, msg as __Msg_Sequencer_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Elected__Sequencer__.Next -> handler.next(value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Elected__Sequencer__.Next -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Sequencer_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Sequencer__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}

class Sharded__Inventory_(private val group: Int, private val config: salvo.std.net.RouteConfig, private val key: (Inventory.Reserve) -> Long?) : Inventory {
    val __mailboxCapacity_: Int = 16
    var __addr_: Int? = null
    val __parked_: MutableMap<Long, __Cont_Sharded__Inventory__> = kotlin.collections.mutableMapOf()
    override fun reserve(__msg_p0_: String, __msg_p1_: Int, __msg_p2_: salvo.SalvoReply) {
        val m: Inventory.Reserve = Inventory.Reserve(sku = __msg_p0_, qty = __msg_p1_, out = __msg_p2_)
        val k: Long = kotlin.run {
            val __pick1_: Long? = key(m)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: Long = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    0L
                }
            }
        }
        val magnitude: Long = (if ((k < 0L)) {
            (0L - k)
        } else {
            k
        })
        var wait: salvo.std.time.Duration = config.firstWait
        while (true) {
            val view: salvo.std.net.RouteView = salvo.std.net.routeView(group)
            val n: Int = salvo.std.core.list.sizePlatform_(view.members)
            if ((n > 0)) {
                val picked: salvo.std.net.RouteMember = kotlin.run {
                    val __pick2_: salvo.std.net.RouteMember? = salvo.std.core.list.getPlatform_(view.members, ((magnitude % (n).toLong())).toInt())
                    when {
                        (__pick2_ != null) -> {
                            val __pick2__2_: salvo.std.net.RouteMember = __pick2_!!
                            __pick2__2_
                        }
                        else -> {
                            throw AssertionError("salvo: unreachable at std.net:1793:83")
                        }
                    }
                }
                val __fwd_to__m1_: Int = picked.addr
                val __fwd_msg__m2_: Inventory.Reserve = m
                salvo.SalvoSched.sendWire(__fwd_to__m1_, __Msg_Inventory_.Reserve(__fwd_msg__m2_.sku, __fwd_msg__m2_.qty, __fwd_msg__m2_.out), __PROTO_Inventory_, __Codec___Msg_Inventory__)
                return
            }
            wait = salvo.std.net.routeWait(group, view, wait, config)
        }
        throw AssertionError("salvo: unreachable at std.net:1789:9")
    }
}

class __Actor_Sharded__Inventory__(private val handler: Sharded__Inventory_) : salvo.SalvoActor {
    override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {
        handler.__addr_ = ctx.addr
        salvo.main.__dispatch_Sharded__Inventory__Inventory_(handler, msg as __Msg_Inventory_)
    }

    override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {
        handler.__addr_ = ctx.addr
        val c = handler.__parked_.remove(slot) ?: return
        when (c) {
            is __Cont_Sharded__Inventory__.Reserve -> handler.reserve(c.__msg_p0_, c.__msg_p1_, value as salvo.SalvoReply)
        }
    }

    @Suppress("REDUNDANT_ELSE_IN_WHEN")
    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {
        val c = handler.__parked_[slot] ?: return Pair(false, null)
        return when (c) {
            is __Cont_Sharded__Inventory__.Reserve -> ({ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.ReplyCodec) })(payload)
            else -> Pair(false, null)
        }
    }

    companion object {
        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = { proto, payload ->
            when (proto) {
                __PROTO_Inventory_ -> salvo.salvoDecode(salvo.SalvoBytes(payload), __Codec___Msg_Inventory__)?.let { kotlin.Pair(true, it) } ?: kotlin.Pair(false, null)
                else -> Pair(false, null)
            }
        }
    }
}


sealed class __Msg_Sequencer_ {
    class Next(val out: salvo.SalvoReply) : __Msg_Sequencer_()
}

object __Codec___Msg_Sequencer__ : salvo.WireCodec<__Msg_Sequencer_> {
    override fun enc(v: __Msg_Sequencer_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Sequencer_.Next -> { salvo.StrCodec.enc("next", out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Sequencer_ = when (salvo.StrCodec.dec(inp)) {
            "next" -> __Msg_Sequencer_.Next(salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Sequencer_: String = "7a5334482e5247f7"


sealed class __Msg_Inventory_ {
    class Reserve(val sku: String, val qty: Int, val out: salvo.SalvoReply) : __Msg_Inventory_()
}

object __Codec___Msg_Inventory__ : salvo.WireCodec<__Msg_Inventory_> {
    override fun enc(v: __Msg_Inventory_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Inventory_.Reserve -> { salvo.StrCodec.enc("reserve", out); salvo.StrCodec.enc(v.sku, out); salvo.IntCodec.enc(v.qty, out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Inventory_ = when (salvo.StrCodec.dec(inp)) {
            "reserve" -> __Msg_Inventory_.Reserve(salvo.StrCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Inventory_: String = "d3482a697a944808"


sealed class __Msg_Search_ {
    class Query(val word: String, val out: salvo.SalvoReply) : __Msg_Search_()
}

object __Codec___Msg_Search__ : salvo.WireCodec<__Msg_Search_> {
    override fun enc(v: __Msg_Search_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Search_.Query -> { salvo.StrCodec.enc("query", out); salvo.StrCodec.enc(v.word, out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Search_ = when (salvo.StrCodec.dec(inp)) {
            "query" -> __Msg_Search_.Query(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Search_: String = "ed817fc30774f01d"


sealed class __Msg_Lookup_ {
    class Lookup(val key: String, val out: salvo.SalvoReply) : __Msg_Lookup_()
}

object __Codec___Msg_Lookup__ : salvo.WireCodec<__Msg_Lookup_> {
    override fun enc(v: __Msg_Lookup_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Lookup_.Lookup -> { salvo.StrCodec.enc("lookup", out); salvo.StrCodec.enc(v.key, out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Lookup_ = when (salvo.StrCodec.dec(inp)) {
            "lookup" -> __Msg_Lookup_.Lookup(salvo.StrCodec.dec(inp), salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Lookup_: String = "7c0f441570dc9a6f"


sealed class __Msg_Gather_ {
    class Scatter(val word: String, val members: List<Int>, val out: salvo.SalvoReply) : __Msg_Gather_()
}

object __Codec___Msg_Gather__ : salvo.WireCodec<__Msg_Gather_> {
    override fun enc(v: __Msg_Gather_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Gather_.Scatter -> { salvo.StrCodec.enc("scatter", out); salvo.StrCodec.enc(v.word, out); salvo.ListCodec(salvo.EffCodec).enc(v.members, out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Gather_ = when (salvo.StrCodec.dec(inp)) {
            "scatter" -> __Msg_Gather_.Scatter(salvo.StrCodec.dec(inp), salvo.ListCodec(salvo.EffCodec).dec(inp), salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Gather_: String = "0291bc402e333bd0"


sealed class __Msg_Race_ {
    class Race(val key: String, val members: List<Int>, val out: salvo.SalvoReply) : __Msg_Race_()
}

object __Codec___Msg_Race__ : salvo.WireCodec<__Msg_Race_> {
    override fun enc(v: __Msg_Race_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Race_.Race -> { salvo.StrCodec.enc("race", out); salvo.StrCodec.enc(v.key, out); salvo.ListCodec(salvo.EffCodec).enc(v.members, out); salvo.ReplyCodec.enc(v.out, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Race_ = when (salvo.StrCodec.dec(inp)) {
            "race" -> __Msg_Race_.Race(salvo.StrCodec.dec(inp), salvo.ListCodec(salvo.EffCodec).dec(inp), salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Race_: String = "fb655970ed453877"


sealed class __Msg_Boot_ {
    class Boot(val done: salvo.SalvoReply) : __Msg_Boot_()
    class Stop(val done: salvo.SalvoReply) : __Msg_Boot_()
}

object __Codec___Msg_Boot__ : salvo.WireCodec<__Msg_Boot_> {
    override fun enc(v: __Msg_Boot_, out: salvo.WireOut) {
        when (v) {
            is __Msg_Boot_.Boot -> { salvo.StrCodec.enc("boot", out); salvo.ReplyCodec.enc(v.done, out) }
            is __Msg_Boot_.Stop -> { salvo.StrCodec.enc("stop", out); salvo.ReplyCodec.enc(v.done, out) }
        }
    }
    override fun dec(inp: salvo.WireIn): __Msg_Boot_ = when (salvo.StrCodec.dec(inp)) {
            "boot" -> __Msg_Boot_.Boot(salvo.ReplyCodec.dec(inp))
            "stop" -> __Msg_Boot_.Stop(salvo.ReplyCodec.dec(inp))
        else -> throw salvo.WireError()
    }
}

const val __PROTO_Boot_: String = "a5a2c563761bc205"


sealed class __Cont_Sequencing_ {
    class Next() : __Cont_Sequencing_()
}


sealed class __Cont_Stocking_ {
    class Reserve(val sku: String, val qty: Int) : __Cont_Stocking_()
}


sealed class __Cont_Indexing_ {
    class Query(val word: String) : __Cont_Indexing_()
}


sealed class __Cont_Looking_ {
    class Lookup(val key: String) : __Cont_Looking_()
}


sealed class __Cont_SlowLooking_ {
    class Lookup(val key: String) : __Cont_SlowLooking_()
    class Answer(val key: String, val out: salvo.SalvoReply) : __Cont_SlowLooking_()
}


sealed class __Priv_SlowLooking_ {
    class Answer(val key: String, val out: salvo.SalvoReply, val fired: salvo.std.time.Fired) : __Priv_SlowLooking_()
}


sealed class __Cont_Scattering_ {
    class Query(val word: String) : __Cont_Scattering_()
}


sealed class __Cont_Gathering_ {
    class Scatter(val word: String, val members: List<Int>) : __Cont_Gathering_()
    class Partial() : __Cont_Gathering_()
}


sealed class __Priv_Gathering_ {
    class Partial(val n: Int) : __Priv_Gathering_()
}


sealed class __Cont_Hedging_ {
    class Lookup(val key: String) : __Cont_Hedging_()
}


sealed class __Cont_Racing_ {
    class Race(val key: String, val members: List<Int>) : __Cont_Racing_()
    class First() : __Cont_Racing_()
}


sealed class __Priv_Racing_ {
    class First(val answer: String) : __Priv_Racing_()
}


sealed class __Cont_Booting_ {
    class Boot() : __Cont_Booting_()
    class Stop() : __Cont_Booting_()
}


sealed class __Cont_Elected__Sequencer__ {
    class Next() : __Cont_Elected__Sequencer__()
}


sealed class __Cont_Sharded__Inventory__ {
    class Reserve(val __msg_p0_: String, val __msg_p1_: Int) : __Cont_Sharded__Inventory__()
}

class __Stub_Sequencer_(private val addr_: Int) : Sequencer {
    override fun next(out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Sequencer_.Next(out), __PROTO_Sequencer_, __Codec___Msg_Sequencer__)
    }
}

class __Stub_Inventory_(private val addr_: Int) : Inventory {
    override fun reserve(sku: String, qty: Int, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Inventory_.Reserve(sku, qty, out), __PROTO_Inventory_, __Codec___Msg_Inventory__)
    }
}

class __Stub_Search_(private val addr_: Int) : Search {
    override fun query(word: String, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Search_.Query(word, out), __PROTO_Search_, __Codec___Msg_Search__)
    }
}

class __Stub_Lookup_(private val addr_: Int) : Lookup {
    override fun lookup(key: String, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Lookup_.Lookup(key, out), __PROTO_Lookup_, __Codec___Msg_Lookup__)
    }
}

class __Stub_Gather_(private val addr_: Int) : Gather {
    override fun scatter(word: String, members: List<Int>, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Gather_.Scatter(word, members, out), __PROTO_Gather_, __Codec___Msg_Gather__)
    }
}

class __Stub_Race_(private val addr_: Int) : Race {
    override fun race(key: String, members: List<Int>, out: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Race_.Race(key, members, out), __PROTO_Race_, __Codec___Msg_Race__)
    }
}

class __Stub_Boot_(private val addr_: Int) : Boot {
    override fun boot(done: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Boot_.Boot(done), __PROTO_Boot_, __Codec___Msg_Boot__)
    }
    override fun stop(done: salvo.SalvoReply) {
        salvo.SalvoSched.sendWire(addr_, __Msg_Boot_.Stop(done), __PROTO_Boot_, __Codec___Msg_Boot__)
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Sequencing_Sequencer_(__handler_: Sequencing, __msg_: __Msg_Sequencer_) {
    when {
        (__msg_ is __Msg_Sequencer_.Next) -> {
            val out = (__msg_ as __Msg_Sequencer_.Next).out
            __handler_.next(out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Stocking_Inventory_(__handler_: Stocking, __msg_: __Msg_Inventory_) {
    when {
        (__msg_ is __Msg_Inventory_.Reserve) -> {
            val sku = (__msg_ as __Msg_Inventory_.Reserve).sku
            val qty = (__msg_ as __Msg_Inventory_.Reserve).qty
            val out = (__msg_ as __Msg_Inventory_.Reserve).out
            __handler_.reserve(sku, qty, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Indexing_Search_(__handler_: Indexing, __msg_: __Msg_Search_) {
    when {
        (__msg_ is __Msg_Search_.Query) -> {
            val word = (__msg_ as __Msg_Search_.Query).word
            val out = (__msg_ as __Msg_Search_.Query).out
            __handler_.query(word, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Looking_Lookup_(__handler_: Looking, __msg_: __Msg_Lookup_) {
    when {
        (__msg_ is __Msg_Lookup_.Lookup) -> {
            val key = (__msg_ as __Msg_Lookup_.Lookup).key
            val out = (__msg_ as __Msg_Lookup_.Lookup).out
            __handler_.lookup(key, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_SlowLooking_Lookup_(__handler_: SlowLooking, __msg_: __Msg_Lookup_) {
    when {
        (__msg_ is __Msg_Lookup_.Lookup) -> {
            val key = (__msg_ as __Msg_Lookup_.Lookup).key
            val out = (__msg_ as __Msg_Lookup_.Lookup).out
            __handler_.lookup(key, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_priv_SlowLooking_(__handler_: SlowLooking, __msg_: __Priv_SlowLooking_) {
    when {
        (__msg_ is __Priv_SlowLooking_.Answer) -> {
            val key = (__msg_ as __Priv_SlowLooking_.Answer).key
            val out = (__msg_ as __Priv_SlowLooking_.Answer).out
            val fired = (__msg_ as __Priv_SlowLooking_.Answer).fired
            __handler_.answer(key, out, fired)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Scattering_Search_(__handler_: Scattering, __msg_: __Msg_Search_) {
    when {
        (__msg_ is __Msg_Search_.Query) -> {
            val word = (__msg_ as __Msg_Search_.Query).word
            val out = (__msg_ as __Msg_Search_.Query).out
            __handler_.query(word, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Gathering_Gather_(__handler_: Gathering, __msg_: __Msg_Gather_) {
    when {
        (__msg_ is __Msg_Gather_.Scatter) -> {
            val word = (__msg_ as __Msg_Gather_.Scatter).word
            val members = (__msg_ as __Msg_Gather_.Scatter).members
            val out = (__msg_ as __Msg_Gather_.Scatter).out
            __handler_.scatter(word, members, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_priv_Gathering_(__handler_: Gathering, __msg_: __Priv_Gathering_) {
    when {
        (__msg_ is __Priv_Gathering_.Partial) -> {
            val n = (__msg_ as __Priv_Gathering_.Partial).n
            __handler_.partial(n)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Hedging_Lookup_(__handler_: Hedging, __msg_: __Msg_Lookup_) {
    when {
        (__msg_ is __Msg_Lookup_.Lookup) -> {
            val key = (__msg_ as __Msg_Lookup_.Lookup).key
            val out = (__msg_ as __Msg_Lookup_.Lookup).out
            __handler_.lookup(key, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Racing_Race_(__handler_: Racing, __msg_: __Msg_Race_) {
    when {
        (__msg_ is __Msg_Race_.Race) -> {
            val key = (__msg_ as __Msg_Race_.Race).key
            val members = (__msg_ as __Msg_Race_.Race).members
            val out = (__msg_ as __Msg_Race_.Race).out
            __handler_.race(key, members, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_priv_Racing_(__handler_: Racing, __msg_: __Priv_Racing_) {
    when {
        (__msg_ is __Priv_Racing_.First) -> {
            val answer = (__msg_ as __Priv_Racing_.First).answer
            __handler_.first(answer)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Booting_Boot_(__handler_: Booting, __msg_: __Msg_Boot_) {
    when {
        (__msg_ is __Msg_Boot_.Boot) -> {
            val done = (__msg_ as __Msg_Boot_.Boot).done
            __handler_.boot(done)
        }
        (__msg_ is __Msg_Boot_.Stop) -> {
            val done = (__msg_ as __Msg_Boot_.Stop).done
            __handler_.stop(done)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Elected__Sequencer__Sequencer_(__handler_: Elected__Sequencer_, __msg_: __Msg_Sequencer_) {
    when {
        (__msg_ is __Msg_Sequencer_.Next) -> {
            val out = (__msg_ as __Msg_Sequencer_.Next).out
            __handler_.next(out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun __dispatch_Sharded__Inventory__Inventory_(__handler_: Sharded__Inventory_, __msg_: __Msg_Inventory_) {
    when {
        (__msg_ is __Msg_Inventory_.Reserve) -> {
            val sku = (__msg_ as __Msg_Inventory_.Reserve).sku
            val qty = (__msg_ as __Msg_Inventory_.Reserve).qty
            val out = (__msg_ as __Msg_Inventory_.Reserve).out
            __handler_.reserve(sku, qty, out)
        }
        else -> throw IllegalStateException("salvo: unreachable arm")
    }
}

