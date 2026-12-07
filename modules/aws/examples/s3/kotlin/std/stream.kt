package salvo.std.stream

fun freshHandle(): Long {
    return salvo.std.runtime.streams.freshHandle()
}


// Factories for the host: one per arm of the union [platform-factory].
object StreamErrors {
    fun invalidUtf8(value: InvalidUtf8): salvo.Union2<InvalidUtf8, StreamFailed> = salvo.Union2.U1(value)
    fun streamFailed(value: StreamFailed): salvo.Union2<InvalidUtf8, StreamFailed> = salvo.Union2.U2(value)
}

data class InvalidUtf8(
    val source: String,
)

object __Codec_InvalidUtf8_ : salvo.WireCodec<InvalidUtf8> {
    override fun enc(v: InvalidUtf8, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.source, out)
    }
    override fun dec(inp: salvo.WireIn): InvalidUtf8 = InvalidUtf8(salvo.StrCodec.dec(inp))
}

data class StreamFailed(
    val source: String,
    val message: String,
)

object __Codec_StreamFailed_ : salvo.WireCodec<StreamFailed> {
    override fun enc(v: StreamFailed, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.source, out)
        salvo.StrCodec.enc(v.message, out)
    }
    override fun dec(inp: salvo.WireIn): StreamFailed = StreamFailed(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun toStr(kind: salvo.Union2<InvalidUtf8, StreamFailed>): String {
    return when {
        (kind is salvo.Union2.U1<*, *>) -> {
            val kind__1_: InvalidUtf8 = ((kind as salvo.Union2.U1<*, *>).value as InvalidUtf8)
            return "not valid UTF-8: ${kind__1_.source}"
        }
        (kind is salvo.Union2.U2<*, *>) -> {
            val kind__2_: StreamFailed = ((kind as salvo.Union2.U2<*, *>).value as StreamFailed)
            return "stream failed: ${kind__2_.source}: ${kind__2_.message}"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream:136:5"))
        }
    }
}

data class InStream(
    val handle: Long,
)

data class OutStream(
    val handle: Long,
)

data class Packet(
    val bytes: salvo.platform.std.core.bytes.Bytes,
    val stream: InStream,
)

class End

object __Codec_End_ : salvo.WireCodec<End> {
    override fun enc(v: End, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): End = End()
}

fun close__Packet_(streams_: Streams, p: Packet): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    val __destructured__1_: Packet = p
    val bytes: salvo.platform.std.core.bytes.Bytes = __destructured__1_.bytes
    val stream: InStream = __destructured__1_.stream
    return streams_.close__InStream_(stream)
}

interface Streams {
    fun readLine(s: InStream): String?
    fun readAll(s: InStream): salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>
    fun readBytes(s: InStream, max: Int): salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>
    fun readTo__InStream_Bytes_Int_(s: InStream, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.Union2<Int, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>
    fun readTo__InStream_Str_(s: InStream, buf: salvo.platform.std.core.string.MutStr): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>
    fun readLineTo(s: InStream, buf: salvo.platform.std.core.string.MutStr): Boolean
    fun position__InStream_(s: InStream): Long
    fun close__InStream_(s: InStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>
    fun write(s: OutStream, text: String): Long
    fun writeLine(s: OutStream, text: String): Long
    fun writeBytes(s: OutStream, data: salvo.platform.std.core.bytes.Bytes): Long
    fun position__OutStream_(s: OutStream): Long
    fun flush(s: OutStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>
    fun close__OutStream_(s: OutStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>
    fun receive(s: InStream, reply: salvo.SalvoReply)
    fun fromBytes(data: salvo.platform.std.core.bytes.Bytes): InStream
}

class __Mon_Streams_(
    private val inner: Streams,
    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),
) : Streams {
    override fun readLine(s: InStream): String? {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readLine(s) } finally { lock.unlock() }
    }
    override fun readAll(s: InStream): salvo.Union2<String, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readAll(s) } finally { lock.unlock() }
    }
    override fun readBytes(s: InStream, max: Int): salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readBytes(s, max) } finally { lock.unlock() }
    }
    override fun readTo__InStream_Bytes_Int_(s: InStream, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.Union2<Int, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readTo__InStream_Bytes_Int_(s, buf, max) } finally { lock.unlock() }
    }
    override fun readTo__InStream_Str_(s: InStream, buf: salvo.platform.std.core.string.MutStr): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readTo__InStream_Str_(s, buf) } finally { lock.unlock() }
    }
    override fun readLineTo(s: InStream, buf: salvo.platform.std.core.string.MutStr): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readLineTo(s, buf) } finally { lock.unlock() }
    }
    override fun position__InStream_(s: InStream): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.position__InStream_(s) } finally { lock.unlock() }
    }
    override fun close__InStream_(s: InStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.close__InStream_(s) } finally { lock.unlock() }
    }
    override fun write(s: OutStream, text: String): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.write(s, text) } finally { lock.unlock() }
    }
    override fun writeLine(s: OutStream, text: String): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.writeLine(s, text) } finally { lock.unlock() }
    }
    override fun writeBytes(s: OutStream, data: salvo.platform.std.core.bytes.Bytes): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.writeBytes(s, data) } finally { lock.unlock() }
    }
    override fun position__OutStream_(s: OutStream): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.position__OutStream_(s) } finally { lock.unlock() }
    }
    override fun flush(s: OutStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.flush(s) } finally { lock.unlock() }
    }
    override fun close__OutStream_(s: OutStream): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.close__OutStream_(s) } finally { lock.unlock() }
    }
    override fun receive(s: InStream, reply: salvo.SalvoReply) {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { inner.receive(s, reply) } finally { lock.unlock() }
    }
    override fun fromBytes(data: salvo.platform.std.core.bytes.Bytes): InStream {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.fromBytes(data) } finally { lock.unlock() }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun pipe(streams_: Streams, from: InStream, to: OutStream, done: salvo.SalvoReply) {
    streams_.receive(from, kotlin.run { val __e0_ = streams_; val __c0_ = to; val __c1_ = done; val __c2_ = 0L; salvo.SalvoSched.mintTask(salvo.SalvoSched.currentPool(), { _: ByteArray -> kotlin.Pair(false, null) }) { __v_ -> salvo.std.stream.pipeStep(__e0_, __c0_, __c1_, __c2_, __v_ as salvo.Union3<Packet, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>) } })
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun pipeStep(streams_: Streams, to: OutStream, done: salvo.SalvoReply, moved: Long, got: salvo.Union3<Packet, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>) {
    when {
        (got is salvo.Union3.U1<*, *, *>) -> {
            val got__1_: Packet = ((got as salvo.Union3.U1<*, *, *>).value as Packet)
            val __destructured__2_: Packet = got__1_
            val bytes: salvo.platform.std.core.bytes.Bytes = __destructured__2_.bytes
            val stream: InStream = __destructured__2_.stream
            val written: Long = streams_.writeBytes(to, bytes)
            streams_.receive(stream, kotlin.run { val __e0_ = streams_; val __c0_ = to; val __c1_ = done; val __c2_ = (moved + written); salvo.SalvoSched.mintTask(salvo.SalvoSched.currentPool(), { _: ByteArray -> kotlin.Pair(false, null) }) { __v_ -> salvo.std.stream.pipeStep(__e0_, __c0_, __c1_, __c2_, __v_ as salvo.Union3<Packet, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>) } })
        }
        (got is salvo.Union3.U2<*, *, *>) -> {
            val got__3_: End = ((got as salvo.Union3.U2<*, *, *>).value as End)
            val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = streams_.close__OutStream_(to)
            when {
                (closed is salvo.Union2.U1<*, *>) -> {
                    val closed__4_: Unit = ((closed as salvo.Union2.U1<*, *>).value as Unit)
                    salvo.SalvoSched.replyWire(done, salvo.Union2.U1<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Ok(moved)), salvo.Union2Codec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_InvalidUtf8_, __Codec_StreamFailed_))))
                }
                (closed is salvo.Union2.U2<*, *>) -> {
                    val closed__5_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
                    salvo.SalvoSched.replyWire(done, salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(closed__5_), salvo.Union2Codec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_InvalidUtf8_, __Codec_StreamFailed_))))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream:381:13"))
                }
            }
        }
        (got is salvo.Union3.U3<*, *, *>) -> {
            val got__6_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((got as salvo.Union3.U3<*, *, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
            val closed: salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = streams_.close__OutStream_(to)
            when {
                (closed is salvo.Union2.U1<*, *>) -> {
                    val closed__7_: Unit = ((closed as salvo.Union2.U1<*, *>).value as Unit)
                }
                (closed is salvo.Union2.U2<*, *>) -> {
                    val closed__8_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((closed as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
                    salvo.std.core.checked.ignore(closed__8_)
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream:392:13"))
                }
            }
            salvo.SalvoSched.replyWire(done, salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(got__6_), salvo.Union2Codec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.Union2Codec(__Codec_InvalidUtf8_, __Codec_StreamFailed_))))
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream:373:5"))
        }
    }
}

data class Lines(
    var s: InStream,
)

fun lines(s: InStream): Lines {
    return Lines(s = s)
}

fun next__Lines_(streams_: Streams, p: Lines): salvo.Union2<String, salvo.std.core.iterator.Finished> {
    val line: String? = streams_.readLine(p.s)
    return when {
        (line != null) -> {
            val line__1_: String = line!!
            return salvo.Union2.U1<String, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(line__1_))
        }
        (line == null) -> {
            return salvo.Union2.U2<String, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream:449:5"))
        }
    }
}

fun close__Lines_(streams_: Streams, p: Lines): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    return streams_.close__InStream_(p.s)
}

data class Chunks(
    var s: InStream,
    var size: Int,
)

fun chunks(s: InStream, size: Int): Chunks {
    return Chunks(s = s, size = size)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun next__Chunks_(streams_: Streams, p: Chunks): salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.iterator.Finished> {
    val got: salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = streams_.readBytes(p.s, p.size)
    if ((got is salvo.Union2.U2<*, *>)) {
        val got__1_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
        salvo.std.core.checked.ignore(got__1_)
        return salvo.Union2.U2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val got__2_: salvo.platform.std.core.bytes.Bytes = ((got as salvo.Union2.U1<*, *>).value as salvo.platform.std.core.bytes.Bytes)
    val data: salvo.platform.std.core.bytes.Bytes = got__2_
    if ((salvo.std.core.bytes.sizePlatform_(data) == 0)) {
        return salvo.Union2.U2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    return salvo.Union2.U1<salvo.platform.std.core.bytes.Bytes, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(data))
}

fun close__Chunks_(streams_: Streams, p: Chunks): salvo.Union2<Unit, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    return streams_.close__InStream_(p.s)
}

fun streamChunkSize(): Int {
    return 65536
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun fillFrom(streams_: Streams, s: InStream, buf: salvo.platform.std.core.bytes.MutBytes): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    var total: Long = 0L
    var reading: Boolean = true
    while (true) {
        if (!(reading)) {
            break
        }
        val got: salvo.Union2<Int, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = streams_.readTo__InStream_Bytes_Int_(s, buf, salvo.std.stream.streamChunkSize())
        if ((got is salvo.Union2.U2<*, *>)) {
            val got__1_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
            return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(got__1_)
        }
        val got__2_: Int = ((got as salvo.Union2.U1<*, *>).value as Int)
        val n: Int = got__2_
        total = (total + (n).toLong())
        if ((n == 0)) {
            reading = false
        }
    }
    return salvo.Union2.U1<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Ok(total))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun copyStream(streams_: Streams, s: InStream, w: OutStream): salvo.Union2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    val buf: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
    var total: Long = 0L
    var copying: Boolean = true
    while (true) {
        if (!(copying)) {
            break
        }
        salvo.std.core.bytes.clearPlatform_(buf)
        val got: salvo.Union2<Int, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = streams_.readTo__InStream_Bytes_Int_(s, buf, salvo.std.stream.streamChunkSize())
        if ((got is salvo.Union2.U2<*, *>)) {
            val got__1_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((got as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
            return salvo.Union2.U2<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(got__1_)
        }
        val got__2_: Int = ((got as salvo.Union2.U1<*, *>).value as Int)
        val n: Int = got__2_
        if ((n == 0)) {
            copying = false
        } else {
            total = (total + streams_.writeBytes(w, buf))
        }
    }
    return salvo.Union2.U1<Long, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Ok(total))
}

fun writeInt(streams_: Streams, s: OutStream, v: Int): Long {
    return streams_.writeBytes(s, salvo.std.stream.fixedBytes((v).toLong(), 4))
}

fun writeLong(streams_: Streams, s: OutStream, v: Long): Long {
    return streams_.writeBytes(s, salvo.std.stream.fixedBytes(v, 8))
}

fun<T> writeValue(streams_: Streams, s: OutStream, v: T, encode: (T) -> salvo.platform.std.core.bytes.Bytes): Long {
    val data: salvo.platform.std.core.bytes.Bytes = encode(v)
    val n: Long = salvo.std.stream.writeInt(streams_, s, salvo.std.core.bytes.sizePlatform_(data))
    return (n + streams_.writeBytes(s, data))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readInt(streams_: Streams, s: InStream): salvo.Union3<Int, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    val r: salvo.Union3<Long, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = salvo.std.stream.readFixed(streams_, s, 4)
    return when {
        (r is salvo.Union3.U1<*, *, *>) -> {
            val r__1_: Long = ((r as salvo.Union3.U1<*, *, *>).value as Long)
            return salvo.Union3.U1<Int, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Ok((r__1_).toInt()))
        }
        (r is salvo.Union3.U2<*, *, *>) -> {
            val r__2_: End = ((r as salvo.Union3.U2<*, *, *>).value as End)
            return salvo.Union3.U2<Int, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(End())
        }
        (r is salvo.Union3.U3<*, *, *>) -> {
            val r__3_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((r as salvo.Union3.U3<*, *, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
            return salvo.Union3.U3<Int, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(r__3_)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.stream:686:5"))
        }
    }
}

fun readLong(streams_: Streams, s: InStream): salvo.Union3<Long, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    return salvo.std.stream.readFixed(streams_, s, 8)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> readValue(streams_: Streams, s: InStream, decode: (salvo.platform.std.core.bytes.Bytes) -> T?): salvo.Union3<T, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    val len: salvo.Union3<Int, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = salvo.std.stream.readInt(streams_, s)
    if ((len is salvo.Union3.U2<*, *, *>)) {
        val len__1_: End = ((len as salvo.Union3.U2<*, *, *>).value as End)
        return salvo.Union3.U2<T, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(End())
    }
    if ((len is salvo.Union3.U3<*, *, *>)) {
        val len__2_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((len as salvo.Union3.U3<*, *, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
        return salvo.Union3.U3<T, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(len__2_)
    }
    val len__3_: Int = ((len as salvo.Union3.U1<*, *, *>).value as Int)
    val n: Int = len__3_
    val data: salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = streams_.readBytes(s, n)
    if ((data is salvo.Union2.U2<*, *>)) {
        val data__4_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((data as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
        val failed: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = data__4_
        return salvo.Union3.U3<T, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Err(failed))
    }
    val data__5_: salvo.platform.std.core.bytes.Bytes = ((data as salvo.Union2.U1<*, *>).value as salvo.platform.std.core.bytes.Bytes)
    val bytes: salvo.platform.std.core.bytes.Bytes = data__5_
    if ((salvo.std.core.bytes.sizePlatform_(bytes) < n)) {
        return salvo.Union3.U3<T, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U2<InvalidUtf8, StreamFailed>(StreamFailed(source = "read_value", message = "the stream ended inside a value")))))
    }
    val v: T? = decode(bytes)
    if ((v == null)) {
        return salvo.Union3.U3<T, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U2<InvalidUtf8, StreamFailed>(StreamFailed(source = "read_value", message = "the bytes are not a value of the type asked for")))))
    }
    val v__6_: T = v!!
    return salvo.Union3.U1<T, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Ok(v__6_))
}

fun fixedBytes(v: Long, width: Int): salvo.platform.std.core.bytes.Bytes {
    val out: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
    var rest: Long = v
    var i: Int = 0
    while (true) {
        if (!((i < width))) {
            break
        }
        var low: Long = (rest % 256L)
        if ((low < 0L)) {
            low = (low + 256L)
        }
        salvo.std.core.bytes.addPlatform_(out, ((low).toInt()).toUByte())
        rest = ((rest - low) / 256L)
        i = (i + 1)
    }
    val back: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
    var j: Int = (width - 1)
    while (true) {
        if (!((j >= 0))) {
            break
        }
        salvo.std.core.bytes.addPlatform_(back, kotlin.run {
            val __pick1_: UByte? = salvo.std.core.bytes.getPlatform_(out, j)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: UByte = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.stream:804:34")
                }
            }
        })
        j = (j - 1)
    }
    return back
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readFixed(streams_: Streams, s: InStream, width: Int): salvo.Union3<Long, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> {
    val r: salvo.Union2<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>> = streams_.readBytes(s, width)
    if ((r is salvo.Union2.U2<*, *>)) {
        val r__1_: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = ((r as salvo.Union2.U2<*, *>).value as salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>)
        val failed: salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>> = r__1_
        return salvo.Union3.U3<Long, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Err(failed))
    }
    val r__2_: salvo.platform.std.core.bytes.Bytes = ((r as salvo.Union2.U1<*, *>).value as salvo.platform.std.core.bytes.Bytes)
    val data: salvo.platform.std.core.bytes.Bytes = r__2_
    if ((salvo.std.core.bytes.sizePlatform_(data) == 0)) {
        return salvo.Union3.U2<Long, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(End())
    }
    if ((salvo.std.core.bytes.sizePlatform_(data) < width)) {
        return salvo.Union3.U3<Long, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Err(salvo.std.core.checked.checked(salvo.Union2.U2<InvalidUtf8, StreamFailed>(StreamFailed(source = "read", message = "the stream ended inside a number")))))
    }
    var first: Long = ((kotlin.run {
        val __pick2_: UByte? = salvo.std.core.bytes.getPlatform_(data, 0)
        when {
            (__pick2_ != null) -> {
                val __pick2__3_: UByte = __pick2_!!
                __pick2__3_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.stream:824:48")
            }
        }
    }).toInt()).toLong()
    if ((first >= 128L)) {
        first = (first - 256L)
    }
    var v: Long = first
    var i: Int = 1
    while (true) {
        if (!((i < width))) {
            break
        }
        v = ((v * 256L) + ((kotlin.run {
            val __pick3_: UByte? = salvo.std.core.bytes.getPlatform_(data, i)
            when {
                (__pick3_ != null) -> {
                    val __pick3__4_: UByte = __pick3_!!
                    __pick3__4_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.stream:831:55")
                }
            }
        }).toInt()).toLong())
        i = (i + 1)
    }
    return salvo.Union3.U1<Long, End, salvo.std.core.checked.Checked<salvo.Union2<InvalidUtf8, StreamFailed>>>(salvo.std.core.result.Ok(v))
}

