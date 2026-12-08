package salvo.std.runtime.streams

val __module_use0_: Streams by kotlin.lazy {
    val __module_use0_: Streams = Streams()
    __module_use0_
}

val __module_use0_0_: StreamTable by kotlin.lazy {
    val __lock___module_use0__ = java.util.concurrent.locks.ReentrantLock()
    val __module_use0_0_: StreamTable = __Mon_StreamTable_(__module_use0_, __lock___module_use0__)
    __module_use0_0_
}

data class HostRead(
    val data: salvo.platform.std.core.bytes.Bytes,
    val error: String?,
)

object __Codec_HostRead_ : salvo.WireCodec<HostRead> {
    override fun enc(v: HostRead, out: salvo.WireOut) {
        salvo.BytesCodec.enc(v.data, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.error, out)
    }
    override fun dec(inp: salvo.WireIn): HostRead = HostRead(salvo.BytesCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

fun hostReadPlatform_(h: salvo.platform.std.runtime.streams.HostIn, max: Int): HostRead = salvo.platform.std.runtime.streams.hostRead(h, max)

fun hostCloseInPlatform_(h: salvo.platform.std.runtime.streams.HostIn) = salvo.platform.std.runtime.streams.hostCloseIn(h)

fun hostWritePlatform_(h: salvo.platform.std.runtime.streams.HostOut, data: salvo.platform.std.core.bytes.Bytes): String? = salvo.platform.std.runtime.streams.hostWrite(h, data)

fun hostFlushPlatform_(h: salvo.platform.std.runtime.streams.HostOut): String? = salvo.platform.std.runtime.streams.hostFlush(h)

fun hostCloseOutPlatform_(h: salvo.platform.std.runtime.streams.HostOut): String? = salvo.platform.std.runtime.streams.hostCloseOut(h)

fun hostBytesInPlatform_(data: salvo.platform.std.core.bytes.Bytes): salvo.platform.std.runtime.streams.HostIn = salvo.platform.std.runtime.streams.hostBytesIn(data)

fun notOursPlatform_(handle: Long): Nothing = salvo.platform.std.runtime.streams.notOurs(handle)

data class Fault(
    val utf8: Boolean,
    val message: String,
)

object __Codec_Fault_ : salvo.WireCodec<Fault> {
    override fun enc(v: Fault, out: salvo.WireOut) {
        salvo.BoolCodec.enc(v.utf8, out)
        salvo.StrCodec.enc(v.message, out)
    }
    override fun dec(inp: salvo.WireIn): Fault = Fault(salvo.BoolCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class InEntry(
    var source: String,
    var host: salvo.platform.std.runtime.streams.HostIn,
    var position: Long,
    var ahead: salvo.platform.std.core.bytes.MutBytes,
    var failed: Fault?,
)

data class OutEntry(
    var source: String,
    var host: salvo.platform.std.runtime.streams.HostOut,
    var position: Long,
    var failed: Fault?,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun dropInEntry(e: InEntry) {
    val __destructured__1_: InEntry = e
    val source: String = __destructured__1_.source
    val host: salvo.platform.std.runtime.streams.HostIn = __destructured__1_.host
    val position: Long = __destructured__1_.position
    val ahead: salvo.platform.std.core.bytes.MutBytes = (__destructured__1_.ahead as salvo.platform.std.core.bytes.MutBytes)
    val failed: Fault? = __destructured__1_.failed
    salvo.std.runtime.streams.hostCloseInPlatform_(host)
}

fun dropOutEntry(e: OutEntry) {
    val __destructured__1_: OutEntry = e
    val source: String = __destructured__1_.source
    val host: salvo.platform.std.runtime.streams.HostOut = __destructured__1_.host
    val position: Long = __destructured__1_.position
    val failed: Fault? = __destructured__1_.failed
    val _closed: String? = salvo.std.runtime.streams.hostCloseOutPlatform_(host)
}

class Busy

object __Codec_Busy_ : salvo.WireCodec<Busy> {
    override fun enc(v: Busy, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Busy = Busy()
}

class Unknown

object __Codec_Unknown_ : salvo.WireCodec<Unknown> {
    override fun enc(v: Unknown, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Unknown = Unknown()
}

data class Pending(
    val handle: Long,
    val done: salvo.SalvoReply,
)

object __Codec_Pending_ : salvo.WireCodec<Pending> {
    override fun enc(v: Pending, out: salvo.WireOut) {
        salvo.LongCodec.enc(v.handle, out)
        salvo.ReplyCodec.enc(v.done, out)
    }
    override fun dec(inp: salvo.WireIn): Pending = Pending(salvo.LongCodec.dec(inp), salvo.ReplyCodec.dec(inp))
}

fun dropPending(p: Pending) {
    val __destructured__1_: Pending = p
    val handle: Long = __destructured__1_.handle
    val done: salvo.SalvoReply = __destructured__1_.done
    salvo.SalvoSched.replyWire(done, Chunk(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = null, source = ""), __Codec_Chunk_)
}

interface StreamTable {
    fun nextHandle(): Long
    fun putIn(handle: Long, e: InEntry)
    fun putOut(handle: Long, e: OutEntry)
    fun takeIn(handle: Long, me: salvo.platform.std.runtime.Parker): TakenIn
    fun takeOut(handle: Long, me: salvo.platform.std.runtime.Parker): TakenOut
    fun forget(handle: Long)
    fun addPending(p: Pending)
    fun takePending(handle: Long): Pending?
}

class __Mon_StreamTable_(
    private val inner: StreamTable,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : StreamTable {
    override fun nextHandle(): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.nextHandle() } finally { lock.unlock() }
    }
    override fun putIn(handle: Long, e: InEntry) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.putIn(handle, e) } finally { lock.unlock() }
    }
    override fun putOut(handle: Long, e: OutEntry) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.putOut(handle, e) } finally { lock.unlock() }
    }
    override fun takeIn(handle: Long, me: salvo.platform.std.runtime.Parker): TakenIn {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.takeIn(handle, me) } finally { lock.unlock() }
    }
    override fun takeOut(handle: Long, me: salvo.platform.std.runtime.Parker): TakenOut {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.takeOut(handle, me) } finally { lock.unlock() }
    }
    override fun forget(handle: Long) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.forget(handle) } finally { lock.unlock() }
    }
    override fun addPending(p: Pending) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.addPending(p) } finally { lock.unlock() }
    }
    override fun takePending(handle: Long): Pending? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.takePending(handle) } finally { lock.unlock() }
    }
}

class Streams : StreamTable {
    var next: Long = 0L
    var inKeys: salvo.platform.std.core.list.MutList<Long> = mutableListOf<Long>()
    var ins: salvo.platform.std.core.list.MutList<InEntry> = mutableListOf<InEntry>()
    var outKeys: salvo.platform.std.core.list.MutList<Long> = mutableListOf<Long>()
    var outs: salvo.platform.std.core.list.MutList<OutEntry> = mutableListOf<OutEntry>()
    var busy: salvo.platform.std.core.list.MutList<Long> = mutableListOf<Long>()
    var waiting: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker> = mutableListOf<salvo.platform.std.runtime.Parker>()
    var pending: salvo.platform.std.core.list.MutList<Pending> = mutableListOf<Pending>()
    override fun nextHandle(): Long {
        next = (next + 1L)
        return next
    }
    override fun putIn(handle: Long, e: InEntry) {
        salvo.std.runtime.streams.unbusy(busy, waiting, handle)
        salvo.std.core.list.addPlatform_(inKeys, handle)
        salvo.std.core.list.addPlatform_(ins, e)
    }
    override fun putOut(handle: Long, e: OutEntry) {
        salvo.std.runtime.streams.unbusy(busy, waiting, handle)
        salvo.std.core.list.addPlatform_(outKeys, handle)
        salvo.std.core.list.addPlatform_(outs, e)
    }
    override fun takeIn(handle: Long, me: salvo.platform.std.runtime.Parker): TakenIn {
        val at: Int = salvo.std.runtime.streams.indexIn(inKeys, handle)
        if ((at >= 0)) {
            val _k: Long? = salvo.std.core.list.removeAtPlatform_(inKeys, at)
            salvo.std.core.list.addPlatform_(busy, handle)
            return TakenIn.InEntry(kotlin.run {
                val __pick1_: InEntry? = salvo.std.core.list.removeAtPlatform_(ins, at)
                when {
                    (__pick1_ != null) -> {
                        val __pick1__1_: InEntry = __pick1_!!
                        __pick1__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.streams:231:42")
                    }
                }
            })
        }
        if ((salvo.std.runtime.streams.indexIn(busy, handle) >= 0)) {
            salvo.std.core.list.addPlatform_(waiting, me)
            return TakenIn.Busy(Busy())
        }
        return TakenIn.Unknown(Unknown())
    }
    override fun takeOut(handle: Long, me: salvo.platform.std.runtime.Parker): TakenOut {
        val at: Int = salvo.std.runtime.streams.indexIn(outKeys, handle)
        if ((at >= 0)) {
            val _k: Long? = salvo.std.core.list.removeAtPlatform_(outKeys, at)
            salvo.std.core.list.addPlatform_(busy, handle)
            return TakenOut.OutEntry(kotlin.run {
                val __pick2_: OutEntry? = salvo.std.core.list.removeAtPlatform_(outs, at)
                when {
                    (__pick2_ != null) -> {
                        val __pick2__1_: OutEntry = __pick2_!!
                        __pick2__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.streams:245:43")
                    }
                }
            })
        }
        if ((salvo.std.runtime.streams.indexIn(busy, handle) >= 0)) {
            salvo.std.core.list.addPlatform_(waiting, me)
            return TakenOut.Busy(Busy())
        }
        return TakenOut.Unknown(Unknown())
    }
    override fun forget(handle: Long) {
        salvo.std.runtime.streams.unbusy(busy, waiting, handle)
    }
    override fun addPending(p: Pending) {
        salvo.std.core.list.addPlatform_(pending, p)
    }
    override fun takePending(handle: Long): Pending? {
        var i: Int = 0
        while (true) {
            if (!((i < salvo.std.core.list.sizePlatform_(pending)))) {
                break
            }
            if ((kotlin.run {
                val __proj__2_: Pending = kotlin.run {
                    val __pick3_: Pending? = salvo.std.core.list.getPlatform_(pending, i)
                    when {
                        (__pick3_ != null) -> {
                            val __pick3__1_: Pending = __pick3_!!
                            __pick3__1_
                        }
                        else -> {
                            throw AssertionError("salvo: unreachable at std.runtime.streams:265:36")
                        }
                    }
                }
                __proj__2_.handle
            } == handle)) {
                return salvo.std.core.list.removeAtPlatform_(pending, i)
            }
            i = (i + 1)
        }
        return null
    }
}

fun indexIn(keys: List<Long>, handle: Long): Int {
    var i: Int = 0
    while (true) {
        if (!((i < salvo.std.core.list.sizePlatform_(keys)))) {
            break
        }
        if ((kotlin.run {
            val __pick4_: Long? = salvo.std.core.list.getPlatform_(keys, i)
            when {
                (__pick4_ != null) -> {
                    val __pick4__1_: Long = __pick4_!!
                    __pick4__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime.streams:279:29")
                }
            }
        } == handle)) {
            return i
        }
        i = (i + 1)
    }
    return (-1)
}

fun unbusy(busy: salvo.platform.std.core.list.MutList<Long>, waiting: salvo.platform.std.core.list.MutList<salvo.platform.std.runtime.Parker>, handle: Long) {
    val at: Int = salvo.std.runtime.streams.indexIn(busy, handle)
    if ((at >= 0)) {
        val _h: Long? = salvo.std.core.list.removeAtPlatform_(busy, at)
    }
    while (true) {
        if (!((salvo.std.core.list.sizePlatform_(waiting) > 0))) {
            break
        }
        salvo.std.runtime.unparkPlatform_(kotlin.run {
            val __pick5_: salvo.platform.std.runtime.Parker? = salvo.std.core.list.removeAtPlatform_(waiting, 0)
            when {
                (__pick5_ != null) -> {
                    val __pick5__1_: salvo.platform.std.runtime.Parker = __pick5_!!
                    __pick5__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.runtime.streams:296:41")
                }
            }
        })
    }
}

fun freshHandle(): Long {
    return __module_use0_0_.nextHandle()
}

fun registerIn(source: String, host: salvo.platform.std.runtime.streams.HostIn, position: Long): Long {
    val handle: Long = salvo.std.runtime.streams.freshHandle()
    __module_use0_0_.putIn(handle, InEntry(source = source, host = host, position = position, ahead = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>()), failed = null))
    return handle
}

fun registerOut(source: String, host: salvo.platform.std.runtime.streams.HostOut, position: Long): Long {
    val handle: Long = salvo.std.runtime.streams.freshHandle()
    __module_use0_0_.putOut(handle, OutEntry(source = source, host = host, position = position, failed = null))
    return handle
}

fun registerBytes(data: salvo.platform.std.core.bytes.Bytes): Long {
    return salvo.std.runtime.streams.registerIn("<bytes>", salvo.std.runtime.streams.hostBytesInPlatform_(data), 0L)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun checkoutIn(handle: Long): InEntry {
    while (true) {
        val got: TakenIn = __module_use0_0_.takeIn(handle, salvo.std.runtime.thisParkerPlatform_())
        if ((got is TakenIn.InEntry)) {
            val e: InEntry = ((got as TakenIn.InEntry).value as InEntry)
            return e
        }
        if ((got is TakenIn.Unknown)) {
            val got__1_: Unknown = ((got as TakenIn.Unknown).value as Unknown)
            salvo.std.runtime.streams.notOursPlatform_(handle)
        }
        salvo.std.runtime.parkPlatform_(salvo.std.runtime.thisParkerPlatform_())
    }
    throw AssertionError("salvo: unreachable at std.runtime.streams:357:5")
    return salvo.std.runtime.streams.checkoutIn(handle)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun checkoutOut(handle: Long): OutEntry {
    while (true) {
        val got: TakenOut = __module_use0_0_.takeOut(handle, salvo.std.runtime.thisParkerPlatform_())
        if ((got is TakenOut.OutEntry)) {
            val e: OutEntry = ((got as TakenOut.OutEntry).value as OutEntry)
            return e
        }
        if ((got is TakenOut.Unknown)) {
            val got__1_: Unknown = ((got as TakenOut.Unknown).value as Unknown)
            salvo.std.runtime.streams.notOursPlatform_(handle)
        }
        salvo.std.runtime.parkPlatform_(salvo.std.runtime.thisParkerPlatform_())
    }
    throw AssertionError("salvo: unreachable at std.runtime.streams:373:5")
    return salvo.std.runtime.streams.checkoutOut(handle)
}

fun checkinIn(handle: Long, e: InEntry) {
    __module_use0_0_.putIn(handle, e)
}

fun checkinOut(handle: Long, e: OutEntry) {
    __module_use0_0_.putOut(handle, e)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun closeIn(handle: Long, e: InEntry): Fault? {
    __module_use0_0_.forget(handle)
    val __destructured__1_: InEntry = e
    val source: String = __destructured__1_.source
    val host: salvo.platform.std.runtime.streams.HostIn = __destructured__1_.host
    val position: Long = __destructured__1_.position
    val ahead: salvo.platform.std.core.bytes.MutBytes = (__destructured__1_.ahead as salvo.platform.std.core.bytes.MutBytes)
    val failed: Fault? = __destructured__1_.failed
    salvo.std.runtime.streams.hostCloseInPlatform_(host)
    return failed
}

fun closeOut(handle: Long, e: OutEntry): Fault? {
    __module_use0_0_.forget(handle)
    val __destructured__1_: OutEntry = e
    val source: String = __destructured__1_.source
    val host: salvo.platform.std.runtime.streams.HostOut = __destructured__1_.host
    val position: Long = __destructured__1_.position
    val failed: Fault? = __destructured__1_.failed
    val flushing: String? = salvo.std.runtime.streams.hostFlushPlatform_(host)
    val closing: String? = salvo.std.runtime.streams.hostCloseOutPlatform_(host)
    if ((failed != null)) {
        val f: Fault = failed!!
        return f
    }
    if ((flushing != null)) {
        val message: String = flushing!!
        return Fault(utf8 = false, message = message)
    }
    if ((closing != null)) {
        val message: String = closing!!
        return Fault(utf8 = false, message = message)
    }
    return null
}

fun record(e: InEntry, message: String): Fault {
    val f: Fault = Fault(utf8 = false, message = message)
    e.failed = f
    return f
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun takeAhead(e: InEntry, n: Int): salvo.platform.std.core.bytes.Bytes {
    val all: Int = salvo.std.core.bytes.sizePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes))
    val front: salvo.platform.std.core.bytes.Bytes = kotlin.run {
        val __pick6_: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.bytes.slicePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes), 0, n)
        when {
            (__pick6_ != null) -> {
                val __pick6__1_: salvo.platform.std.core.bytes.Bytes = __pick6_!!
                __pick6__1_
            }
            else -> {
                salvo.std.core.bytes.bytesOf(mutableListOf<UByte>())
            }
        }
    }
    val rest: salvo.platform.std.core.bytes.Bytes = kotlin.run {
        val __pick7_: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.bytes.slicePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes), n, all)
        when {
            (__pick7_ != null) -> {
                val __pick7__2_: salvo.platform.std.core.bytes.Bytes = __pick7_!!
                __pick7__2_
            }
            else -> {
                salvo.std.core.bytes.bytesOf(mutableListOf<UByte>())
            }
        }
    }
    e.ahead = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>(rest))
    e.position = (e.position + (n).toLong())
    return front
}

data class Pulled(
    val data: salvo.platform.std.core.bytes.Bytes,
    val end: Boolean,
    val fault: Fault?,
)

object __Codec_Pulled_ : salvo.WireCodec<Pulled> {
    override fun enc(v: Pulled, out: salvo.WireOut) {
        salvo.BytesCodec.enc(v.data, out)
        salvo.BoolCodec.enc(v.end, out)
        salvo.OptCodec(__Codec_Fault_).enc(v.fault, out)
    }
    override fun dec(inp: salvo.WireIn): Pulled = Pulled(salvo.BytesCodec.dec(inp), salvo.BoolCodec.dec(inp), salvo.OptCodec(__Codec_Fault_).dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readLine(e: InEntry): Pulled {
    if ((e.failed != null)) {
        val f: Fault = e.failed!!
        return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = f)
    }
    while (true) {
        val at: Int? = salvo.std.core.bytes.indexOfPlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes), (10).toUByte())
        if ((at != null)) {
            val i: Int = at!!
            val line: salvo.platform.std.core.bytes.Bytes = salvo.std.runtime.streams.takeAhead(e, (i + 1))
            var n: Int = (salvo.std.core.bytes.sizePlatform_(line) - 1)
            if (((n > 0) && ((kotlin.run {
                val __pick8_: UByte? = salvo.std.core.bytes.getPlatform_(line, (n - 1))
                when {
                    (__pick8_ != null) -> {
                        val __pick8__1_: UByte = __pick8_!!
                        __pick8__1_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std.runtime.streams:477:52")
                    }
                }
            }).toInt() == 13))) {
                n = (n - 1)
            }
            return Pulled(data = kotlin.run {
                val __pick9_: salvo.platform.std.core.bytes.Bytes? = salvo.std.core.bytes.slicePlatform_(line, 0, n)
                when {
                    (__pick9_ != null) -> {
                        val __pick9__2_: salvo.platform.std.core.bytes.Bytes = __pick9_!!
                        __pick9__2_
                    }
                    else -> {
                        salvo.std.core.bytes.bytesOf(mutableListOf<UByte>())
                    }
                }
            }, end = false, fault = null)
        }
        val got: HostRead = salvo.std.runtime.streams.hostReadPlatform_(e.host, 8192)
        if ((got.error != null)) {
            val message: String = got.error!!
            return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = salvo.std.runtime.streams.record(e, message))
        }
        if ((salvo.std.core.bytes.sizePlatform_(got.data) == 0)) {
            if ((salvo.std.core.bytes.sizePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes)) == 0)) {
                return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = null)
            }
            val rest: salvo.platform.std.core.bytes.Bytes = salvo.std.runtime.streams.takeAhead(e, salvo.std.core.bytes.sizePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes)))
            return Pulled(data = rest, end = false, fault = null)
        }
        salvo.std.core.bytes.appendPlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes), got.data)
    }
    throw AssertionError("salvo: unreachable at std.runtime.streams:472:5")
    return salvo.std.runtime.streams.readLine(e)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readAll(e: InEntry): Pulled {
    if ((e.failed != null)) {
        val f: Fault = e.failed!!
        return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = f)
    }
    val out: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>(salvo.std.runtime.streams.takeAhead(e, salvo.std.core.bytes.sizePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes)))))
    while (true) {
        val got: HostRead = salvo.std.runtime.streams.hostReadPlatform_(e.host, 65536)
        if ((got.error != null)) {
            val message: String = got.error!!
            return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = salvo.std.runtime.streams.record(e, message))
        }
        if ((salvo.std.core.bytes.sizePlatform_(got.data) == 0)) {
            return Pulled(data = salvo.platform.std.core.bytes.copy(out), end = true, fault = null)
        }
        e.position = (e.position + (salvo.std.core.bytes.sizePlatform_(got.data)).toLong())
        salvo.std.core.bytes.appendPlatform_(out, got.data)
    }
    throw AssertionError("salvo: unreachable at std.runtime.streams:506:5")
    return salvo.std.runtime.streams.readAll(e)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readUpTo(e: InEntry, max: Int): Pulled {
    if ((e.failed != null)) {
        val f: Fault = e.failed!!
        return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = f)
    }
    if ((max <= 0)) {
        return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = false, fault = null)
    }
    if ((salvo.std.core.bytes.sizePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes)) > 0)) {
        var n: Int = max
        if ((salvo.std.core.bytes.sizePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes)) < n)) {
            n = salvo.std.core.bytes.sizePlatform_((e.ahead as salvo.platform.std.core.bytes.MutBytes))
        }
        return Pulled(data = salvo.std.runtime.streams.takeAhead(e, n), end = false, fault = null)
    }
    val got: HostRead = salvo.std.runtime.streams.hostReadPlatform_(e.host, max)
    if ((got.error != null)) {
        val message: String = got.error!!
        return Pulled(data = salvo.std.core.bytes.bytesOf(mutableListOf<UByte>()), end = true, fault = salvo.std.runtime.streams.record(e, message))
    }
    e.position = (e.position + (salvo.std.core.bytes.sizePlatform_(got.data)).toLong())
    return Pulled(data = got.data, end = (salvo.std.core.bytes.sizePlatform_(got.data) == 0), fault = null)
}

fun decode(e: InEntry, data: salvo.platform.std.core.bytes.Bytes): String? {
    val text: String? = salvo.std.core.bytes.strOfBytesPlatform_(data)
    if ((text == null)) {
        e.failed = Fault(utf8 = true, message = "")
    }
    return text
}

fun recordOut(e: OutEntry, message: String) {
    e.failed = Fault(utf8 = false, message = message)
}

fun write(e: OutEntry, data: salvo.platform.std.core.bytes.Bytes): Long {
    if ((e.failed != null)) {
        val earlier: Fault = e.failed!!
        return 0L
    }
    val failed: String? = salvo.std.runtime.streams.hostWritePlatform_(e.host, data)
    if ((failed != null)) {
        val message: String = failed!!
        salvo.std.runtime.streams.recordOut(e, message)
        return 0L
    }
    e.position = (e.position + (salvo.std.core.bytes.sizePlatform_(data)).toLong())
    return (salvo.std.core.bytes.sizePlatform_(data)).toLong()
}

fun flush(e: OutEntry): Fault? {
    val failed: String? = salvo.std.runtime.streams.hostFlushPlatform_(e.host)
    if ((failed != null)) {
        val message: String = failed!!
        e.failed = Fault(utf8 = false, message = message)
    }
    val f: Fault? = e.failed
    e.failed = null
    return f
}

data class Chunk(
    val data: salvo.platform.std.core.bytes.Bytes,
    val end: Boolean,
    val fault: Fault?,
    val source: String,
)

object __Codec_Chunk_ : salvo.WireCodec<Chunk> {
    override fun enc(v: Chunk, out: salvo.WireOut) {
        salvo.BytesCodec.enc(v.data, out)
        salvo.BoolCodec.enc(v.end, out)
        salvo.OptCodec(__Codec_Fault_).enc(v.fault, out)
        salvo.StrCodec.enc(v.source, out)
    }
    override fun dec(inp: salvo.WireIn): Chunk = Chunk(salvo.BytesCodec.dec(inp), salvo.BoolCodec.dec(inp), salvo.OptCodec(__Codec_Fault_).dec(inp), salvo.StrCodec.dec(inp))
}

fun receive(handle: Long, done: salvo.SalvoReply) {
    __module_use0_0_.addPending(Pending(handle = handle, done = done))
    salvo.std.runtime.externalBegin()
    salvo.std.runtime.streams.startReader(handle)
}

fun startReader(handle: Long) {
    salvo.std.runtime.startThreadPlatform_(fun() {
        salvo.std.runtime.streams.readAndAnswer(handle)
    })
}

fun readAndAnswer(handle: Long) {
    val e: InEntry = salvo.std.runtime.streams.checkoutIn(handle)
    val got: Pulled = salvo.std.runtime.streams.readUpTo(e, 65536)
    val source: String = e.source
    if ((got.end || !((got.fault == null)))) {
        val _closed: Fault? = salvo.std.runtime.streams.closeIn(handle, e)
    } else {
        salvo.std.runtime.streams.checkinIn(handle, e)
    }
    val p: Pending? = __module_use0_0_.takePending(handle)
    if ((p != null)) {
        val found: Pending = p!!
        val __destructured__1_: Pending = found
        val _h: Long = __destructured__1_.handle
        val done: salvo.SalvoReply = __destructured__1_.done
        salvo.SalvoSched.replyWire(done, Chunk(data = got.data, end = got.end, fault = got.fault, source = source), __Codec_Chunk_)
    }
    salvo.std.runtime.externalEnd()
}

fun takeForHost(handle: Long): InEntry {
    val e: InEntry = salvo.std.runtime.streams.checkoutIn(handle)
    __module_use0_0_.forget(handle)
    return e
}


sealed interface TakenIn {
    val value: Any?
    data class InEntry(override val value: salvo.std.runtime.streams.InEntry) : TakenIn
    data class Busy(override val value: salvo.std.runtime.streams.Busy) : TakenIn
    data class Unknown(override val value: salvo.std.runtime.streams.Unknown) : TakenIn
}


sealed interface TakenOut {
    val value: Any?
    data class OutEntry(override val value: salvo.std.runtime.streams.OutEntry) : TakenOut
    data class Busy(override val value: salvo.std.runtime.streams.Busy) : TakenOut
    data class Unknown(override val value: salvo.std.runtime.streams.Unknown) : TakenOut
}

