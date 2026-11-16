package salvo.std.core.bytes

fun bytesOf(elems: MutableList<UByte>): salvo.platform.std.core.bytes.Bytes {
    val out: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.emptyBytesPlatform_()
    for (b in elems) {
        salvo.std.core.bytes.addPlatform_(out, b)
    }
    return out
}

fun mutBytes(parts: MutableList<salvo.platform.std.core.bytes.Bytes>): salvo.platform.std.core.bytes.MutBytes {
    val out: salvo.platform.std.core.bytes.MutBytes = salvo.std.core.bytes.emptyBytesPlatform_()
    for (part in parts) {
        salvo.std.core.bytes.appendPlatform_(out, part)
    }
    return out
}

fun emptyBytesPlatform_(): salvo.platform.std.core.bytes.MutBytes = salvo.platform.std.core.bytes.emptyBytes()

fun toBytesPlatform_(str: String): salvo.platform.std.core.bytes.Bytes = salvo.platform.std.core.bytes.toBytes(str)

fun strOfBytesPlatform_(data: salvo.platform.std.core.bytes.Bytes): String? = salvo.platform.std.core.bytes.strOfBytes(data)

fun eqPlatform_(a: salvo.platform.std.core.bytes.Bytes, b: salvo.platform.std.core.bytes.Bytes): Boolean = salvo.platform.std.core.bytes.eq(a, b)

fun sizePlatform_(data: salvo.platform.std.core.bytes.Bytes): Int = salvo.platform.std.core.bytes.size(data)

fun getPlatform_(data: salvo.platform.std.core.bytes.Bytes, index: Int): UByte? = salvo.platform.std.core.bytes.get(data, index)

fun slicePlatform_(data: salvo.platform.std.core.bytes.Bytes, start: Int, end: Int): salvo.platform.std.core.bytes.Bytes? = salvo.platform.std.core.bytes.slice(data, start, end)

fun indexOfPlatform_(data: salvo.platform.std.core.bytes.Bytes, byte: UByte): Int? = salvo.platform.std.core.bytes.indexOf(data, byte)

fun addPlatform_(data: salvo.platform.std.core.bytes.MutBytes, byte: UByte) = salvo.platform.std.core.bytes.add(data, byte)

fun appendPlatform_(data: salvo.platform.std.core.bytes.MutBytes, more: salvo.platform.std.core.bytes.Bytes) = salvo.platform.std.core.bytes.append(data, more)

fun setPlatform_(data: salvo.platform.std.core.bytes.MutBytes, index: Int, byte: UByte): Boolean = salvo.platform.std.core.bytes.set(data, index, byte)

fun clearPlatform_(data: salvo.platform.std.core.bytes.MutBytes) = salvo.platform.std.core.bytes.clear(data)

fun toStrPlatform_(data: salvo.platform.std.core.bytes.Bytes): String = salvo.platform.std.core.bytes.toStr(data)

fun toHexPlatform_(data: salvo.platform.std.core.bytes.Bytes): String = salvo.platform.std.core.bytes.toHex(data)

fun iter(data: salvo.platform.std.core.bytes.Bytes): BytesIter {
    return BytesIter(data = data, at = 0)
}

data class BytesIter(
    var data: salvo.platform.std.core.bytes.Bytes,
    var at: Int,
)

fun next(p: BytesIter): salvo.Union2<UByte, salvo.std.core.iterator.Finished> {
    val b: UByte? = salvo.std.core.bytes.getPlatform_(p.data, p.at)
    if ((b == null)) {
        return salvo.Union2.U2<UByte, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at + 1)
    val b__1_: UByte = b!!
    return salvo.Union2.U1<UByte, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(b__1_))
}

