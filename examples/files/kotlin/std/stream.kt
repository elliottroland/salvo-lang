package salvo.std.stream

fun freshHandle(): Long {
    return salvo.std.runtime.streams.freshHandle()
}


sealed interface StreamError {
    val value: Any?
    data class InvalidUtf8(override val value: salvo.std.stream.InvalidUtf8) : StreamError
    data class StreamFailed(override val value: salvo.std.stream.StreamFailed) : StreamError
}

// Factories for the host: one per arm of the union [platform-factory].
object StreamErrors {
    fun invalidUtf8(value: InvalidUtf8): StreamError = StreamError.InvalidUtf8(value)
    fun streamFailed(value: StreamFailed): StreamError = StreamError.StreamFailed(value)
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
fun toStr(kind: StreamError): String {
    return when {
        (kind is StreamError.InvalidUtf8) -> {
            val kindInvalidutf8: InvalidUtf8 = ((kind as StreamError.InvalidUtf8).value as InvalidUtf8)
            return "not valid UTF-8: ${kindInvalidutf8.source}"
        }
        (kind is StreamError.StreamFailed) -> {
            val kindStreamfailed: StreamFailed = ((kind as StreamError.StreamFailed).value as StreamFailed)
            return "stream failed: ${kindStreamfailed.source}: ${kindStreamfailed.message}"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:136:5"))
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

class Read_End_

object __Codec_Read_End_ : salvo.WireCodec<Read_End_> {
    override fun enc(v: Read_End_, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): Read_End_ = Read_End_()
}


sealed interface Read<out T, out E> {
    val value: Any?
    data class Ok<T, E>(override val value: T) : Read<T, E>
    data class End<T, E>(override val value: salvo.std.stream.Read_End_) : Read<T, E>
    data class Err<T, E>(override val value: E) : Read<T, E>
}

fun Packet_close(streams_: Streams, p: Packet): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> {
    val __destructured__1_: Packet = p
    val bytes: salvo.platform.std.core.bytes.Bytes = __destructured__1_.bytes
    val stream: InStream = __destructured__1_.stream
    return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>>>(streams_.inClose(stream), "returned\u001Fstd/stream:231:5\u001Fstd/stream/Packet.close")
}

interface Streams {
    fun readLine(s: InStream): String?
    fun readAll(s: InStream): salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<StreamError>>
    fun readBytes(s: InStream, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<StreamError>>
    fun readToBytes(s: InStream, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<StreamError>>
    fun readToStr(s: InStream, buf: salvo.platform.std.core.string.MutStr): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>
    fun readLineTo(s: InStream, buf: salvo.platform.std.core.string.MutStr): Boolean
    fun inPosition(s: InStream): Long
    fun inClose(s: InStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>>
    fun write(s: OutStream, text: String): Long
    fun writeLine(s: OutStream, text: String): Long
    fun writeBytes(s: OutStream, data: salvo.platform.std.core.bytes.Bytes): Long
    fun outPosition(s: OutStream): Long
    fun flush(s: OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>>
    fun outClose(s: OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>>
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
    override fun readAll(s: InStream): salvo.std.core.result.Result<String, salvo.std.core.checked.Checked<StreamError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readAll(s) } finally { lock.unlock() }
    }
    override fun readBytes(s: InStream, max: Int): salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<StreamError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readBytes(s, max) } finally { lock.unlock() }
    }
    override fun readToBytes(s: InStream, buf: salvo.platform.std.core.bytes.MutBytes, max: Int): salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<StreamError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readToBytes(s, buf, max) } finally { lock.unlock() }
    }
    override fun readToStr(s: InStream, buf: salvo.platform.std.core.string.MutStr): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readToStr(s, buf) } finally { lock.unlock() }
    }
    override fun readLineTo(s: InStream, buf: salvo.platform.std.core.string.MutStr): Boolean {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.readLineTo(s, buf) } finally { lock.unlock() }
    }
    override fun inPosition(s: InStream): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.inPosition(s) } finally { lock.unlock() }
    }
    override fun inClose(s: InStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.inClose(s) } finally { lock.unlock() }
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
    override fun outPosition(s: OutStream): Long {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.outPosition(s) } finally { lock.unlock() }
    }
    override fun flush(s: OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.flush(s) } finally { lock.unlock() }
    }
    override fun outClose(s: OutStream): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> {
        kotlin.check(!lock.isHeldByCurrentThread) { "salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]" }
        lock.lock()
        try { return inner.outClose(s) } finally { lock.unlock() }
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
    streams_.receive(from, kotlin.run { val __e0_ = streams_; val __c0_ = to; val __c1_ = done; val __c2_ = 0L; salvo.SalvoSched.mintTask(salvo.SalvoSched.currentPool(), { _: ByteArray -> kotlin.Pair(false, null) }) { __v_ -> salvo.std.stream.pipeStep(__e0_, __c0_, __c1_, __c2_, __v_ as Read<Packet, salvo.std.core.checked.Checked<StreamError>>) } })
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun pipeStep(streams_: Streams, to: OutStream, done: salvo.SalvoReply, moved: Long, got: Read<Packet, salvo.std.core.checked.Checked<StreamError>>) {
    when {
        (got is Read.Ok<*, *>) -> {
            val gotOk: Packet = ((got as Read.Ok<*, *>).value as Packet)
            val __destructured__1_: Packet = gotOk
            val bytes: salvo.platform.std.core.bytes.Bytes = __destructured__1_.bytes
            val stream: InStream = __destructured__1_.stream
            val written: Long = streams_.writeBytes(to, bytes)
            streams_.receive(stream, kotlin.run { val __e0_ = streams_; val __c0_ = to; val __c1_ = done; val __c2_ = (moved + written); salvo.SalvoSched.mintTask(salvo.SalvoSched.currentPool(), { _: ByteArray -> kotlin.Pair(false, null) }) { __v_ -> salvo.std.stream.pipeStep(__e0_, __c0_, __c1_, __c2_, __v_ as Read<Packet, salvo.std.core.checked.Checked<StreamError>>) } })
        }
        (got is Read.End<*, *>) -> {
            val got__2_: Read_End_ = ((got as Read.End<*, *>).value as Read_End_)
            val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> = streams_.outClose(to)
            when {
                (closed is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val closed__3_: Unit = ((closed as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                    salvo.SalvoSched.replyWire(done, salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<StreamError>>(moved), salvo.unions.salvo_std_core_result_ResultCodec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_std_stream_StreamErrorCodec())))
                }
                (closed is salvo.std.core.result.Result.Err<*, *>) -> {
                    val __trace11_: salvo.Trace? = salvo.traceOf(closed)
                    val closed__4_: salvo.std.core.checked.Checked<StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
                    salvo.SalvoSched.replyWire(done, salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<StreamError>>(closed__4_), __trace11_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_std_stream_StreamErrorCodec())))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:386:13"))
                }
            }
        }
        (got is Read.Err<*, *>) -> {
            val got__5_: salvo.std.core.checked.Checked<StreamError> = ((got as Read.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
            val closed: salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> = streams_.outClose(to)
            when {
                (closed is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val closed__6_: Unit = ((closed as salvo.std.core.result.Result.Ok<*, *>).value as Unit)
                }
                (closed is salvo.std.core.result.Result.Err<*, *>) -> {
                    val closedErr: salvo.std.core.checked.Checked<StreamError> = ((closed as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
                    salvo.std.core.checked.ignore(closedErr)
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:397:13"))
                }
            }
            salvo.SalvoSched.replyWire(done, salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<StreamError>>(got__5_), salvo.unions.salvo_std_core_result_ResultCodec(salvo.LongCodec, salvo.std.core.checked.__Codec_Checked_(salvo.unions.salvo_std_stream_StreamErrorCodec())))
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:378:5"))
        }
    }
}

data class Lines(
    var s: InStream,
)

fun lines(s: InStream): Lines {
    return Lines(s = s)
}

fun Lines_next(streams_: Streams, p: Lines): String? {
    val line: String? = streams_.readLine(p.s)
    return when {
        (line != null) -> {
            val line__1_: String = line!!
            return line__1_
        }
        (line == null) -> {
            return null
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:454:5"))
        }
    }
}

fun Lines_close(streams_: Streams, p: Lines): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> {
    return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>>>(streams_.inClose(p.s), "returned\u001Fstd/stream:468:5\u001Fstd/stream/Lines.close")
}

data class Chunks(
    var s: InStream,
    var size: Int,
)

fun chunks(s: InStream, size: Int): Chunks {
    return Chunks(s = s, size = size)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun Chunks_next(streams_: Streams, p: Chunks): salvo.platform.std.core.bytes.Bytes? {
    val got: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<StreamError>> = streams_.readBytes(p.s, p.size)
    return when {
        (got is salvo.std.core.result.Result.Err<*, *>) -> {
            val gotErr: salvo.std.core.checked.Checked<StreamError> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
            salvo.std.core.checked.ignore(gotErr)
            return null
        }
        (got is salvo.std.core.result.Result.Ok<*, *>) -> {
            val gotOk4: salvo.platform.std.core.bytes.Bytes = ((got as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
            val data: salvo.platform.std.core.bytes.Bytes = gotOk4
            if ((salvo.std.core.bytes.sizePlatform_(data) == 0)) {
                return null
            }
            return data
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:521:5"))
        }
    }
}

fun Chunks_close(streams_: Streams, p: Chunks): salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>> {
    return salvo.returnedAt<salvo.std.core.result.Result<Unit, salvo.std.core.checked.Checked<StreamError>>>(streams_.inClose(p.s), "returned\u001Fstd/stream:541:5\u001Fstd/stream/Chunks.close")
}

fun streamChunkSize(): Int {
    return 65536
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun fillFrom(streams_: Streams, s: InStream, buf: salvo.platform.std.core.bytes.MutBytes): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>> {
    var total: Long = 0L
    var reading: Boolean = true
    while (true) {
        if (!(reading)) {
            break
        }
        val got: salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<StreamError>> = streams_.readToBytes(s, buf, salvo.std.stream.streamChunkSize())
        when {
            (got is salvo.std.core.result.Result.Err<*, *>) -> {
                val __trace7_: salvo.Trace? = salvo.traceOf(got)
                val got__1_: salvo.std.core.checked.Checked<StreamError> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<StreamError>>(got__1_), __trace7_), "returned\u001Fstd/stream:586:17\u001Fstd/stream/fill_from")
            }
            (got is salvo.std.core.result.Result.Ok<*, *>) -> {
                val gotOk2: Int = ((got as salvo.std.core.result.Result.Ok<*, *>).value as Int)
                val n: Int = gotOk2
                total = (total + (n).toLong())
                if ((n == 0)) {
                    reading = false
                }
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:584:9"))
            }
        }
    }
    return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>>(salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<StreamError>>(total), "returned\u001Fstd/stream:597:5\u001Fstd/stream/fill_from")
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun copyStream(streams_: Streams, s: InStream, w: OutStream): salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>> {
    val buf: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.mutBytes(mutableListOf<salvo.platform.std.core.bytes.Bytes>())
    var total: Long = 0L
    var copying: Boolean = true
    while (true) {
        if (!(copying)) {
            break
        }
        salvo.std.core.bytes.clearPlatform_(buf)
        val got: salvo.std.core.result.Result<Int, salvo.std.core.checked.Checked<StreamError>> = streams_.readToBytes(s, buf, salvo.std.stream.streamChunkSize())
        when {
            (got is salvo.std.core.result.Result.Err<*, *>) -> {
                val __trace8_: salvo.Trace? = salvo.traceOf(got)
                val got__1_: salvo.std.core.checked.Checked<StreamError> = ((got as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
                return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>>(salvo.carriedTrace<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>>(salvo.std.core.result.Result.Err<Long, salvo.std.core.checked.Checked<StreamError>>(got__1_), __trace8_), "returned\u001Fstd/stream:618:17\u001Fstd/stream/copy_stream")
            }
            (got is salvo.std.core.result.Result.Ok<*, *>) -> {
                val gotOk3: Int = ((got as salvo.std.core.result.Result.Ok<*, *>).value as Int)
                val n: Int = gotOk3
                if ((n == 0)) {
                    copying = false
                } else {
                    total = (total + streams_.writeBytes(w, buf))
                }
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:616:9"))
            }
        }
    }
    return salvo.returnedAt<salvo.std.core.result.Result<Long, salvo.std.core.checked.Checked<StreamError>>>(salvo.std.core.result.Result.Ok<Long, salvo.std.core.checked.Checked<StreamError>>(total), "returned\u001Fstd/stream:630:5\u001Fstd/stream/copy_stream")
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
fun readInt(streams_: Streams, s: InStream): Read<Int, salvo.std.core.checked.Checked<StreamError>> {
    val r: Read<Long, salvo.std.core.checked.Checked<StreamError>> = salvo.std.stream.readFixed(streams_, s, 4)
    return when {
        (r is Read.Ok<*, *>) -> {
            val rOk: Long = ((r as Read.Ok<*, *>).value as Long)
            return Read.Ok<Int, salvo.std.core.checked.Checked<StreamError>>((rOk).toInt())
        }
        (r is Read.End<*, *>) -> {
            val r__1_: Read_End_ = ((r as Read.End<*, *>).value as Read_End_)
            return Read.End<Int, salvo.std.core.checked.Checked<StreamError>>(Read_End_())
        }
        (r is Read.Err<*, *>) -> {
            val r__2_: salvo.std.core.checked.Checked<StreamError> = ((r as Read.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
            return Read.Err<Int, salvo.std.core.checked.Checked<StreamError>>(r__2_)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:703:5"))
        }
    }
}

fun readLong(streams_: Streams, s: InStream): Read<Long, salvo.std.core.checked.Checked<StreamError>> {
    return salvo.std.stream.readFixed(streams_, s, 8)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> readValue(streams_: Streams, s: InStream, decode: (salvo.platform.std.core.bytes.Bytes) -> T?): Read<T, salvo.std.core.checked.Checked<StreamError>> {
    val len: Read<Int, salvo.std.core.checked.Checked<StreamError>> = salvo.std.stream.readInt(streams_, s)
    if ((len is Read.End<*, *>)) {
        val len__1_: Read_End_ = ((len as Read.End<*, *>).value as Read_End_)
        return Read.End<T, salvo.std.core.checked.Checked<StreamError>>(Read_End_())
    }
    return when {
        (len is Read.Err<*, *>) -> {
            val len__2_: salvo.std.core.checked.Checked<StreamError> = ((len as Read.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
            return Read.Err<T, salvo.std.core.checked.Checked<StreamError>>(len__2_)
        }
        (len is Read.Ok<*, *>) -> {
            val lenOk: Int = ((len as Read.Ok<*, *>).value as Int)
            val n: Int = lenOk
            val data: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<StreamError>> = streams_.readBytes(s, n)
            when {
                (data is salvo.std.core.result.Result.Err<*, *>) -> {
                    val dataErr: salvo.std.core.checked.Checked<StreamError> = ((data as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
                    val failed: salvo.std.core.checked.Checked<StreamError> = dataErr
                    return Read.Err<T, salvo.std.core.checked.Checked<StreamError>>(failed)
                }
                (data is salvo.std.core.result.Result.Ok<*, *>) -> {
                    val dataOk: salvo.platform.std.core.bytes.Bytes = ((data as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
                    val bytes: salvo.platform.std.core.bytes.Bytes = dataOk
                    if ((salvo.std.core.bytes.sizePlatform_(bytes) < n)) {
                        return Read.Err<T, salvo.std.core.checked.Checked<StreamError>>(salvo.std.core.checked.checked(StreamError.StreamFailed(StreamFailed(source = "read_value", message = "the stream ended inside a value"))))
                    }
                    val v: T? = decode(bytes)
                    if ((v == null)) {
                        return Read.Err<T, salvo.std.core.checked.Checked<StreamError>>(salvo.std.core.checked.checked(StreamError.StreamFailed(StreamFailed(source = "read_value", message = "the bytes are not a value of the type asked for"))))
                    }
                    val value: T = (salvo.unsome((v as Any?)!!) as T)
                    return Read.Ok<T, salvo.std.core.checked.Checked<StreamError>>(value)
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:783:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:776:5"))
        }
    }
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
                    val __kept1_: UByte = __pick1_!!
                    __kept1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std/stream:835:34")
                }
            }
        })
        j = (j - 1)
    }
    return back
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun readFixed(streams_: Streams, s: InStream, width: Int): Read<Long, salvo.std.core.checked.Checked<StreamError>> {
    val r: salvo.std.core.result.Result<salvo.platform.std.core.bytes.Bytes, salvo.std.core.checked.Checked<StreamError>> = streams_.readBytes(s, width)
    return when {
        (r is salvo.std.core.result.Result.Err<*, *>) -> {
            val rErr: salvo.std.core.checked.Checked<StreamError> = ((r as salvo.std.core.result.Result.Err<*, *>).value as salvo.std.core.checked.Checked<StreamError>)
            val failed: salvo.std.core.checked.Checked<StreamError> = rErr
            return Read.Err<Long, salvo.std.core.checked.Checked<StreamError>>(failed)
        }
        (r is salvo.std.core.result.Result.Ok<*, *>) -> {
            val rOk2: salvo.platform.std.core.bytes.Bytes = ((r as salvo.std.core.result.Result.Ok<*, *>).value as salvo.platform.std.core.bytes.Bytes)
            val data: salvo.platform.std.core.bytes.Bytes = rOk2
            if ((salvo.std.core.bytes.sizePlatform_(data) == 0)) {
                return Read.End<Long, salvo.std.core.checked.Checked<StreamError>>(Read_End_())
            }
            if ((salvo.std.core.bytes.sizePlatform_(data) < width)) {
                return Read.Err<Long, salvo.std.core.checked.Checked<StreamError>>(salvo.std.core.checked.checked(StreamError.StreamFailed(StreamFailed(source = "read", message = "the stream ended inside a number"))))
            }
            var first: Long = ((kotlin.run {
                val __pick2_: UByte? = salvo.std.core.bytes.getPlatform_(data, 0)
                when {
                    (__pick2_ != null) -> {
                        val __kept2_: UByte = __pick2_!!
                        __kept2_
                    }
                    else -> {
                        throw AssertionError("salvo: unreachable at std/stream:859:56")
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
                            val __kept3_: UByte = __pick3_!!
                            __kept3_
                        }
                        else -> {
                            throw AssertionError("salvo: unreachable at std/stream:866:63")
                        }
                    }
                }).toInt()).toLong())
                i = (i + 1)
            }
            return Read.Ok<Long, salvo.std.core.checked.Checked<StreamError>>(v)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/stream:844:5"))
        }
    }
}

