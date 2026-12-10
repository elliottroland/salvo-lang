package salvo.std.core.range

data class RangeIter(
    var end: Int,
    var step: Int,
    var i: Int,
)

object __Codec_RangeIter_ : salvo.WireCodec<RangeIter> {
    override fun enc(v: RangeIter, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.end, out)
        salvo.IntCodec.enc(v.step, out)
        salvo.IntCodec.enc(v.i, out)
    }
    override fun dec(inp: salvo.WireIn): RangeIter = RangeIter(salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun range__Int_Int_Int_(start: Int, end: Int, step: Int): RangeIter {
    return RangeIter(end = end, step = step, i = start)
}

fun next(p: RangeIter): Int? {
    val value: Int = p.i
    if ((((p.step == 0) || ((p.step > 0) && (p.i >= p.end))) || ((p.step < 0) && (p.i <= p.end)))) {
        return null
    }
    p.i = (p.i + p.step)
    return value
}

fun range__Int_Int_(start: Int, end: Int): RangeIter {
    val step: Int = (if ((start < end)) {
        1
    } else if ((start > end)) {
        (-1)
    } else {
        0
    })
    return salvo.std.core.range.range__Int_Int_Int_(start, end, step)
}

fun range__Int_(end: Int): RangeIter {
    return salvo.std.core.range.range__Int_Int_(0, end)
}

fun InRange_qualifies_(n: Int, lo: Int, hi: Int): Boolean {
    return ((n >= lo) && (n <= hi))
}

