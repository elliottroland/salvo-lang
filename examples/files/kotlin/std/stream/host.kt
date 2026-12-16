package salvo.std.stream.host

interface RawStreams {
    fun rawReadLine(handle: Long): String?
    fun rawReadAll(handle: Long): salvo.std.core.result.Result<String, salvo.std.stream.StreamError>
    fun rawReadBytes(handle: Long, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>
    fun rawReadToBytes(handle: Long, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.std.core.result.Result<Int, salvo.std.stream.StreamError>
    fun rawReadToStr(handle: Long, buf: salvo.platform.std.core.string.MutStr): salvo.std.core.result.Result<Long, salvo.std.stream.StreamError>
    fun rawReadLineToStr(handle: Long, buf: salvo.platform.std.core.string.MutStr): Boolean
    fun rawReadPosition(handle: Long): Long
    fun rawCloseRead(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError>
    fun rawWrite(handle: Long, text: String): Long
    fun rawWriteBytes(handle: Long, data: salvo.platform.std.core.bytes.Bytes): Long
    fun rawWritePosition(handle: Long): Long
    fun rawFlush(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError>
    fun rawCloseWrite(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError>
    fun rawReceive(handle: Long, reply: salvo.SalvoReply)
    fun rawFromBytes(data: salvo.platform.std.core.bytes.Bytes): Long
}

class __Mon_RawStreams_(
    private val inner: RawStreams,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : RawStreams {
    override fun rawReadLine(handle: Long): String? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawReadLine(handle) } finally { lock.unlock() }
    }
    override fun rawReadAll(handle: Long): salvo.std.core.result.Result<String, salvo.std.stream.StreamError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawReadAll(handle) } finally { lock.unlock() }
    }
    override fun rawReadBytes(handle: Long, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawReadBytes(handle, max) } finally { lock.unlock() }
    }
    override fun rawReadToBytes(handle: Long, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.std.core.result.Result<Int, salvo.std.stream.StreamError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawReadToBytes(handle, buf, max) } finally { lock.unlock() }
    }
    override fun rawReadToStr(handle: Long, buf: salvo.platform.std.core.string.MutStr): salvo.std.core.result.Result<Long, salvo.std.stream.StreamError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawReadToStr(handle, buf) } finally { lock.unlock() }
    }
    override fun rawReadLineToStr(handle: Long, buf: salvo.platform.std.core.string.MutStr): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawReadLineToStr(handle, buf) } finally { lock.unlock() }
    }
    override fun rawReadPosition(handle: Long): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawReadPosition(handle) } finally { lock.unlock() }
    }
    override fun rawCloseRead(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawCloseRead(handle) } finally { lock.unlock() }
    }
    override fun rawWrite(handle: Long, text: String): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawWrite(handle, text) } finally { lock.unlock() }
    }
    override fun rawWriteBytes(handle: Long, data: salvo.platform.std.core.bytes.Bytes): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawWriteBytes(handle, data) } finally { lock.unlock() }
    }
    override fun rawWritePosition(handle: Long): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawWritePosition(handle) } finally { lock.unlock() }
    }
    override fun rawFlush(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawFlush(handle) } finally { lock.unlock() }
    }
    override fun rawCloseWrite(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawCloseWrite(handle) } finally { lock.unlock() }
    }
    override fun rawReceive(handle: Long, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.rawReceive(handle, reply) } finally { lock.unlock() }
    }
    override fun rawFromBytes(data: salvo.platform.std.core.bytes.Bytes): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.rawFromBytes(data) } finally { lock.unlock() }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun hostReceived(reply: salvo.SalvoReply, handle: Long, got: salvo.std.stream.Read<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>) {
    when {
        (got is salvo.std.stream.Read.Ok<*, *>) -> {
            val got__1_: salvo.platform.std.core.bytes.Bytes = ((got as salvo.std.stream.Read.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
            reply.send(salvo.std.stream.Read.Ok<salvo.std.stream.Packet, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.stream.Packet(bytes = got__1_, stream = salvo.std.stream.InStream(handle = handle))))
        }
        (got is salvo.std.stream.Read.End<*, *>) -> {
            val got__2_: salvo.std.stream.Read_End_ = ((got as salvo.std.stream.Read.End<*, *>).value as salvo.std.stream.Read_End_)
            reply.send(salvo.std.stream.Read.End<salvo.std.stream.Packet, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(got__2_))
        }
        (got is salvo.std.stream.Read.Err<*, *>) -> {
            val got__3_: salvo.std.stream.StreamError = ((got as salvo.std.stream.Read.Err<*, *>).value as salvo.std.stream.StreamError)
            reply.send(salvo.std.stream.Read.Err<salvo.std.stream.Packet, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(got__3_)))
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:126:5"))
        }
    }
}

class HostRawStreams : RawStreams {
    override fun rawReadLine(handle: Long): String? {
        return salvo.std.stream.host.nextLine(handle)
    }
    override fun rawReadAll(handle: Long): salvo.std.core.result.Result<String, salvo.std.stream.StreamError> {
        val e: salvo.std.runtime.streams.InEntry = salvo.std.runtime.streams.checkoutIn(handle)
        val r: salvo.std.runtime.streams.Pulled = salvo.std.runtime.streams.readAll(e)
        val source: String = e.source
        if ((r.fault != null)) {
            val f: salvo.std.runtime.streams.Fault = r.fault!!
            salvo.std.runtime.streams.checkinIn(handle, e)
            return salvo.std.core.result.Result.Err<String, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, f))
        }
        val text: String? = salvo.std.runtime.streams.decode(e, r.data)
        salvo.std.runtime.streams.checkinIn(handle, e)
        if ((text != null)) {
            val t: String = text!!
            return salvo.std.core.result.Result.Ok<String, salvo.std.stream.StreamError>(t)
        }
        return salvo.std.core.result.Result.Err<String, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, salvo.std.runtime.streams.Fault(utf8 = true, message = "")))
    }
    override fun rawReadBytes(handle: Long, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError> {
        val e: salvo.std.runtime.streams.InEntry = salvo.std.runtime.streams.checkoutIn(handle)
        val r: salvo.std.runtime.streams.Pulled = salvo.std.runtime.streams.readUpTo(e, max)
        val source: String = e.source
        salvo.std.runtime.streams.checkinIn(handle, e)
        if ((r.fault != null)) {
            val f: salvo.std.runtime.streams.Fault = r.fault!!
            return salvo.std.core.result.Result.Err<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, f))
        }
        return salvo.std.core.result.Result.Ok<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>(r.data)
    }
    override fun rawReadToBytes(handle: Long, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.std.core.result.Result<Int, salvo.std.stream.StreamError> {
        val e: salvo.std.runtime.streams.InEntry = salvo.std.runtime.streams.checkoutIn(handle)
        val r: salvo.std.runtime.streams.Pulled = salvo.std.runtime.streams.readUpTo(e, max)
        val source: String = e.source
        salvo.std.runtime.streams.checkinIn(handle, e)
        if ((r.fault != null)) {
            val f: salvo.std.runtime.streams.Fault = r.fault!!
            return salvo.std.core.result.Result.Err<Int, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, f))
        }
        salvo.std.core.bytes.appendPlatform_(buf, r.data)
        return salvo.std.core.result.Result.Ok<Int, salvo.std.stream.StreamError>(salvo.std.core.bytes.sizePlatform_(r.data))
    }
    override fun rawReadToStr(handle: Long, buf: salvo.platform.std.core.string.MutStr): salvo.std.core.result.Result<Long, salvo.std.stream.StreamError> {
        val e: salvo.std.runtime.streams.InEntry = salvo.std.runtime.streams.checkoutIn(handle)
        val r: salvo.std.runtime.streams.Pulled = salvo.std.runtime.streams.readAll(e)
        val source: String = e.source
        if ((r.fault != null)) {
            val f: salvo.std.runtime.streams.Fault = r.fault!!
            salvo.std.runtime.streams.checkinIn(handle, e)
            return salvo.std.core.result.Result.Err<Long, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, f))
        }
        val count: Long = (salvo.std.core.bytes.sizePlatform_(r.data)).toLong()
        val text: String? = salvo.std.runtime.streams.decode(e, r.data)
        salvo.std.runtime.streams.checkinIn(handle, e)
        if ((text != null)) {
            val t: String = text!!
            salvo.std.core.string.appendPlatform_(buf, t)
            return salvo.std.core.result.Result.Ok<Long, salvo.std.stream.StreamError>(count)
        }
        return salvo.std.core.result.Result.Err<Long, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, salvo.std.runtime.streams.Fault(utf8 = true, message = "")))
    }
    override fun rawReadLineToStr(handle: Long, buf: salvo.platform.std.core.string.MutStr): Boolean {
        val line: String? = salvo.std.stream.host.nextLine(handle)
        if ((line != null)) {
            val t: String = line!!
            salvo.std.core.string.appendPlatform_(buf, t)
            return true
        }
        return false
    }
    override fun rawReadPosition(handle: Long): Long {
        val e: salvo.std.runtime.streams.InEntry = salvo.std.runtime.streams.checkoutIn(handle)
        val at: Long = e.position
        salvo.std.runtime.streams.checkinIn(handle, e)
        return at
    }
    override fun rawCloseRead(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> {
        val e: salvo.std.runtime.streams.InEntry = salvo.std.runtime.streams.checkoutIn(handle)
        val source: String = e.source
        val failed: salvo.std.runtime.streams.Fault? = salvo.std.runtime.streams.closeIn(handle, e)
        if ((failed != null)) {
            val f: salvo.std.runtime.streams.Fault = failed!!
            return salvo.std.core.result.Result.Err<Unit, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, f))
        }
        return salvo.std.core.result.Result.Ok<Unit, salvo.std.stream.StreamError>(Unit)
    }
    override fun rawWrite(handle: Long, text: String): Long {
        val e: salvo.std.runtime.streams.OutEntry = salvo.std.runtime.streams.checkoutOut(handle)
        val n: Long = salvo.std.runtime.streams.write(e, salvo.std.core.bytes.toBytesPlatform_(text))
        salvo.std.runtime.streams.checkinOut(handle, e)
        return n
    }
    override fun rawWriteBytes(handle: Long, data: salvo.platform.std.core.bytes.Bytes): Long {
        val e: salvo.std.runtime.streams.OutEntry = salvo.std.runtime.streams.checkoutOut(handle)
        val n: Long = salvo.std.runtime.streams.write(e, data)
        salvo.std.runtime.streams.checkinOut(handle, e)
        return n
    }
    override fun rawWritePosition(handle: Long): Long {
        val e: salvo.std.runtime.streams.OutEntry = salvo.std.runtime.streams.checkoutOut(handle)
        val at: Long = e.position
        salvo.std.runtime.streams.checkinOut(handle, e)
        return at
    }
    override fun rawFlush(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> {
        val e: salvo.std.runtime.streams.OutEntry = salvo.std.runtime.streams.checkoutOut(handle)
        val source: String = e.source
        val failed: salvo.std.runtime.streams.Fault? = salvo.std.runtime.streams.flush(e)
        salvo.std.runtime.streams.checkinOut(handle, e)
        if ((failed != null)) {
            val f: salvo.std.runtime.streams.Fault = failed!!
            return salvo.std.core.result.Result.Err<Unit, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, f))
        }
        return salvo.std.core.result.Result.Ok<Unit, salvo.std.stream.StreamError>(Unit)
    }
    override fun rawCloseWrite(handle: Long): salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> {
        val e: salvo.std.runtime.streams.OutEntry = salvo.std.runtime.streams.checkoutOut(handle)
        val source: String = e.source
        val failed: salvo.std.runtime.streams.Fault? = salvo.std.runtime.streams.closeOut(handle, e)
        if ((failed != null)) {
            val f: salvo.std.runtime.streams.Fault = failed!!
            return salvo.std.core.result.Result.Err<Unit, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(source, f))
        }
        return salvo.std.core.result.Result.Ok<Unit, salvo.std.stream.StreamError>(Unit)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun rawReceive(handle: Long, reply: salvo.SalvoReply) {
        salvo.std.runtime.streams.receive(handle, kotlin.run { val __c0_ = reply; salvo.SalvoSched.mintTask(salvo.SalvoSched.currentPool(), { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.std.runtime.streams.__Codec_Chunk_) }) { __v_ -> salvo.std.stream.host.chunkReceived(__c0_, __v_ as salvo.std.runtime.streams.Chunk) } })
    }
    override fun rawFromBytes(data: salvo.platform.std.core.bytes.Bytes): Long {
        return salvo.std.runtime.streams.registerBytes(data)
    }
}

fun chunkReceived(reply: salvo.SalvoReply, c: salvo.std.runtime.streams.Chunk) {
    if ((c.fault != null)) {
        val f: salvo.std.runtime.streams.Fault = c.fault!!
        salvo.SalvoSched.replyWire(reply, salvo.std.stream.Read.Err<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>(salvo.std.stream.host.kind(c.source, f)), salvo.unions.salvo_std_stream_ReadCodec(salvo.BytesCodec, salvo.unions.salvo_std_stream_StreamErrorCodec()))
    } else if (c.end) {
        salvo.SalvoSched.replyWire(reply, salvo.std.stream.Read.End<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>(salvo.std.stream.Read_End_()), salvo.unions.salvo_std_stream_ReadCodec(salvo.BytesCodec, salvo.unions.salvo_std_stream_StreamErrorCodec()))
    } else {
        salvo.SalvoSched.replyWire(reply, salvo.std.stream.Read.Ok<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>(c.data), salvo.unions.salvo_std_stream_ReadCodec(salvo.BytesCodec, salvo.unions.salvo_std_stream_StreamErrorCodec()))
    }
}

fun nextLine(handle: Long): String? {
    val e: salvo.std.runtime.streams.InEntry = salvo.std.runtime.streams.checkoutIn(handle)
    val r: salvo.std.runtime.streams.Pulled = salvo.std.runtime.streams.readLine(e)
    var text: String? = null
    if ((!(r.end) && (r.fault == null))) {
        text = salvo.std.runtime.streams.decode(e, r.data)
    }
    salvo.std.runtime.streams.checkinIn(handle, e)
    return text
}

fun kind(source: String, f: salvo.std.runtime.streams.Fault): salvo.std.stream.StreamError {
    if (f.utf8) {
        return salvo.std.stream.StreamError.InvalidUtf8(salvo.std.stream.InvalidUtf8(source = source))
    }
    return salvo.std.stream.StreamError.StreamFailed(salvo.std.stream.StreamFailed(source = source, message = f.message))
}

class DefaultStreams(private val __dep0_: RawStreams) : salvo.std.stream.Streams {
    override fun readLine(s: salvo.std.stream.InStream): String? {
        return __dep0_.rawReadLine(s.handle)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readAll(s: salvo.std.stream.InStream): salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val r: salvo.std.core.result.Result<String, salvo.std.stream.StreamError> = __dep0_.rawReadAll(s.handle)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: String = ((r as salvo.std.core.result.Result.Ok<*, *>).value as String)
                return salvo.std.core.result.Result.Ok<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(r__1_)
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val r__2_: salvo.std.stream.StreamError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.stream.StreamError)
                return salvo.std.core.result.Result.Err<String, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(r__2_))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:367:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readBytes(s: salvo.std.stream.InStream, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val r: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError> = __dep0_.rawReadBytes(s.handle, max)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: salvo.platform.std.core.bytes.Bytes = ((r as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
                return salvo.std.core.result.Result.Ok<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(r__1_)
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val r__2_: salvo.std.stream.StreamError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.stream.StreamError)
                return salvo.std.core.result.Result.Err<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(r__2_))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:379:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readTo__InStream_Bytes_Int_(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val r: salvo.std.core.result.Result<Int, salvo.std.stream.StreamError> = __dep0_.rawReadToBytes(s.handle, buf, max)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Int = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Int)
                return salvo.std.core.result.Result.Ok<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(r__1_)
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val r__2_: salvo.std.stream.StreamError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.stream.StreamError)
                return salvo.std.core.result.Result.Err<Int, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(r__2_))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:391:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun readTo__InStream_Str_(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.string.MutStr): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val r: salvo.std.core.result.Result<Long, salvo.std.stream.StreamError> = __dep0_.rawReadToStr(s.handle, buf)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Long = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Long)
                return salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(r__1_)
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val r__2_: salvo.std.stream.StreamError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.stream.StreamError)
                return salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(r__2_))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:403:9"))
            }
        }
    }
    override fun readLineTo(s: salvo.std.stream.InStream, buf: salvo.platform.std.core.string.MutStr): Boolean {
        return __dep0_.rawReadLineToStr(s.handle, buf)
    }
    override fun position__InStream_(s: salvo.std.stream.InStream): Long {
        return __dep0_.rawReadPosition(s.handle)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun close__InStream_(s: salvo.std.stream.InStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val r: salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> = __dep0_.rawCloseRead(s.handle)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Unit = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                return salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(Unit)
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val r__2_: salvo.std.stream.StreamError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.stream.StreamError)
                return salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(r__2_))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:423:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun receive(s: salvo.std.stream.InStream, reply: salvo.SalvoReply) {
        val handle: Long = s.handle
        __dep0_.rawReceive(handle, kotlin.run { val __c0_ = reply; val __c1_ = handle; salvo.SalvoSched.mintTask(salvo.SalvoSched.currentPool(), { __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), salvo.unions.salvo_std_stream_ReadCodec(salvo.BytesCodec, salvo.unions.salvo_std_stream_StreamErrorCodec())) }) { __v_ -> salvo.std.stream.host.hostReceived(__c0_, __c1_, __v_ as salvo.std.stream.Read<salvo.platform.std.core.bytes.Bytes, salvo.std.stream.StreamError>) } })
    }
    override fun fromBytes(data: salvo.platform.std.core.bytes.Bytes): salvo.std.stream.InStream {
        return salvo.std.stream.InStream(handle = __dep0_.rawFromBytes(data))
    }
    override fun write(s: salvo.std.stream.OutStream, text: String): Long {
        return __dep0_.rawWrite(s.handle, text)
    }
    override fun writeLine(s: salvo.std.stream.OutStream, text: String): Long {
        return __dep0_.rawWrite(s.handle, "${text}\n")
    }
    override fun writeBytes(s: salvo.std.stream.OutStream, data: salvo.platform.std.core.bytes.Bytes): Long {
        return __dep0_.rawWriteBytes(s.handle, data)
    }
    override fun position__OutStream_(s: salvo.std.stream.OutStream): Long {
        return __dep0_.rawWritePosition(s.handle)
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun flush(s: salvo.std.stream.OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val r: salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> = __dep0_.rawFlush(s.handle)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Unit = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                return salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(Unit)
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val r__2_: salvo.std.stream.StreamError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.stream.StreamError)
                return salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(r__2_))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:464:9"))
            }
        }
    }
    @Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
    override fun close__OutStream_(s: salvo.std.stream.OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>> {
        val r: salvo.std.core.result.Result<Unit, salvo.std.stream.StreamError> = __dep0_.rawCloseWrite(s.handle)
        return when {
            (r is salvo.std.core.result.Result.Ok<*, *>) -> {
                val r__1_: Unit = ((r as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                return salvo.std.core.result.Result.Ok<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(Unit)
            }
            (r is salvo.std.core.result.Result.Err<*, *>) -> {
                val r__2_: salvo.std.stream.StreamError = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.stream.StreamError)
                return salvo.std.core.result.Result.Err<Unit, salvo.std.core.checked.Checked<salvo.std.stream.StreamError>>(salvo.std.core.checked.checked(r__2_))
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream.host:476:9"))
            }
        }
    }
}

