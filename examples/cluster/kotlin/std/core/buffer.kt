package salvo.std.core.buffer

fun intBuffer(size: Int, fill: Int): salvo.platform.std.core.buffer.MutIntBuffer {
    return salvo.std.core.buffer.newIntPlatform_(size, fill)
}

fun longBuffer(size: Int, fill: Long): salvo.platform.std.core.buffer.MutLongBuffer {
    return salvo.std.core.buffer.newLongPlatform_(size, fill)
}

fun size__IntBuffer_(buf: salvo.platform.std.core.buffer.IntBuffer): Int {
    return salvo.std.core.buffer.intSizePlatform_(buf)
}

fun size__LongBuffer_(buf: salvo.platform.std.core.buffer.LongBuffer): Int {
    return salvo.std.core.buffer.longSizePlatform_(buf)
}

fun get__IntBuffer_Int_(buf: salvo.platform.std.core.buffer.IntBuffer, index: Int): Int? {
    if (salvo.std.core.index.Idx_qualifies_(index, buf, ::size__IntBuffer_)) {
        return salvo.std.core.buffer.intGetPlatform_(buf, (index + 0))
    }
    return null
}

fun get__LongBuffer_Int_(buf: salvo.platform.std.core.buffer.LongBuffer, index: Int): Long? {
    if (salvo.std.core.index.Idx_qualifies_(index, buf, ::size__LongBuffer_)) {
        return salvo.std.core.buffer.longGetPlatform_(buf, (index + 0))
    }
    return null
}

fun get__IntBuffer_IdxInt_(buf: salvo.platform.std.core.buffer.IntBuffer, index: Int): Int {
    return salvo.std.core.buffer.intGetPlatform_(buf, (index + 0))
}

fun get__LongBuffer_IdxInt_(buf: salvo.platform.std.core.buffer.LongBuffer, index: Int): Long {
    return salvo.std.core.buffer.longGetPlatform_(buf, (index + 0))
}

fun replace__IntBuffer_Int_Int_(buf: salvo.platform.std.core.buffer.MutIntBuffer, index: Int, value: Int): Int {
    return salvo.std.core.buffer.intReplacePlatform_(buf, (index + 0), value)
}

fun replace__LongBuffer_Int_Long_(buf: salvo.platform.std.core.buffer.MutLongBuffer, index: Int, value: Long): Long {
    return salvo.std.core.buffer.longReplacePlatform_(buf, (index + 0), value)
}

fun clear__IntBuffer_Int_(buf: salvo.platform.std.core.buffer.MutIntBuffer, fill: Int) {
    salvo.std.core.buffer.intClearPlatform_(buf, fill)
}

fun clear__LongBuffer_Long_(buf: salvo.platform.std.core.buffer.MutLongBuffer, fill: Long) {
    salvo.std.core.buffer.longClearPlatform_(buf, fill)
}

fun iter__IntBuffer_(buf: salvo.platform.std.core.buffer.IntBuffer): IntBufferIter {
    return IntBufferIter(buf = buf, at = 0)
}

data class IntBufferIter(
    var buf: salvo.platform.std.core.buffer.IntBuffer,
    var at: Int,
)

fun next__IntBufferIter_(p: IntBufferIter): salvo.Union2<Int, salvo.std.core.iterator.Finished> {
    if ((p.at >= salvo.std.core.buffer.intSizePlatform_(p.buf))) {
        return salvo.Union2.U2<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val value: Int = salvo.std.core.buffer.intGetPlatform_(p.buf, p.at)
    p.at = (p.at + 1)
    return salvo.Union2.U1<Int, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(value))
}

fun iter__LongBuffer_(buf: salvo.platform.std.core.buffer.LongBuffer): LongBufferIter {
    return LongBufferIter(buf = buf, at = 0)
}

data class LongBufferIter(
    var buf: salvo.platform.std.core.buffer.LongBuffer,
    var at: Int,
)

fun next__LongBufferIter_(p: LongBufferIter): salvo.Union2<Long, salvo.std.core.iterator.Finished> {
    if ((p.at >= salvo.std.core.buffer.longSizePlatform_(p.buf))) {
        return salvo.Union2.U2<Long, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val value: Long = salvo.std.core.buffer.longGetPlatform_(p.buf, p.at)
    p.at = (p.at + 1)
    return salvo.Union2.U1<Long, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(value))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun toStr__IntBuffer_(buf: salvo.platform.std.core.buffer.IntBuffer): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>("["))
    val __pass__1_: salvo.std.core.range.RangeIter = salvo.std.core.range.range__Int_(salvo.std.core.buffer.size__IntBuffer_(buf))
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.range.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val i: Int = __emitted__3_
                if ((i > 0)) {
                    salvo.std.core.string.appendPlatform_(out, ", ")
                }
                salvo.std.core.string.appendPlatform_(out, (salvo.std.core.buffer.intGetPlatform_(buf, i)).toString())
            }
            else -> {
                break
            }
        }
    }
    salvo.std.core.string.appendPlatform_(out, "]")
    return out.toString()
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun toStr__LongBuffer_(buf: salvo.platform.std.core.buffer.LongBuffer): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>("["))
    val __pass__1_: salvo.std.core.range.RangeIter = salvo.std.core.range.range__Int_(salvo.std.core.buffer.size__LongBuffer_(buf))
    while (true) {
        val __step__2_: salvo.Union2<Int, salvo.std.core.iterator.Finished> = salvo.std.core.range.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: Int = ((__step__2_ as salvo.Union2.U1<*, *>).value as Int)
                val i: Int = __emitted__3_
                if ((i > 0)) {
                    salvo.std.core.string.appendPlatform_(out, ", ")
                }
                salvo.std.core.string.appendPlatform_(out, (salvo.std.core.buffer.longGetPlatform_(buf, i)).toString())
            }
            else -> {
                break
            }
        }
    }
    salvo.std.core.string.appendPlatform_(out, "]")
    return out.toString()
}

fun newIntPlatform_(size: Int, fill: Int): salvo.platform.std.core.buffer.MutIntBuffer = salvo.platform.std.core.buffer.newInt(size, fill)

fun intSizePlatform_(buf: salvo.platform.std.core.buffer.IntBuffer): Int = salvo.platform.std.core.buffer.intSize(buf)

fun intGetPlatform_(buf: salvo.platform.std.core.buffer.IntBuffer, index: Int): Int = salvo.platform.std.core.buffer.intGet(buf, index)

fun intReplacePlatform_(buf: salvo.platform.std.core.buffer.MutIntBuffer, index: Int, value: Int): Int = salvo.platform.std.core.buffer.intReplace(buf, index, value)

fun intClearPlatform_(buf: salvo.platform.std.core.buffer.MutIntBuffer, fill: Int) = salvo.platform.std.core.buffer.intClear(buf, fill)

fun newLongPlatform_(size: Int, fill: Long): salvo.platform.std.core.buffer.MutLongBuffer = salvo.platform.std.core.buffer.newLong(size, fill)

fun longSizePlatform_(buf: salvo.platform.std.core.buffer.LongBuffer): Int = salvo.platform.std.core.buffer.longSize(buf)

fun longGetPlatform_(buf: salvo.platform.std.core.buffer.LongBuffer, index: Int): Long = salvo.platform.std.core.buffer.longGet(buf, index)

fun longReplacePlatform_(buf: salvo.platform.std.core.buffer.MutLongBuffer, index: Int, value: Long): Long = salvo.platform.std.core.buffer.longReplace(buf, index, value)

fun longClearPlatform_(buf: salvo.platform.std.core.buffer.MutLongBuffer, fill: Long) = salvo.platform.std.core.buffer.longClear(buf, fill)

