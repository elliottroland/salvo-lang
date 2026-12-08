package salvo.std.core.set

fun<T> Set_platform_(elems: MutableList<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): salvo.platform.std.core.set.Set<T> = salvo.platform.std.core.set.Set(elems, hash, eq)

fun<T> Mut_Set_platform_(elems: MutableList<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): salvo.platform.std.core.set.MutSet<T> = salvo.platform.std.core.set.Mut_Set(elems, hash, eq)

fun<T, E> setByPlatform_(e_: E, size: Int, init: (E, Int) -> T, hash: (T) -> Long, eq: (T, T) -> Boolean): salvo.platform.std.core.set.Set<T> = salvo.platform.std.core.set.setBy(size, { __x0_ -> init(e_, __x0_) }, hash, eq)

fun<T, E> mutSetByPlatform_(e_: E, size: Int, init: (E, Int) -> T, hash: (T) -> Long, eq: (T, T) -> Boolean): salvo.platform.std.core.set.MutSet<T> = salvo.platform.std.core.set.mutSetBy(size, { __x0_ -> init(e_, __x0_) }, hash, eq)

fun<T> toSetPlatform_(list: List<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): salvo.platform.std.core.set.Set<T> = salvo.platform.std.core.set.toSet(list, hash, eq)

fun<T> addPlatform_(set: salvo.platform.std.core.set.MutSet<T>, elem: T, hash: (T) -> Long, eq: (T, T) -> Boolean): Boolean = salvo.platform.std.core.set.add(set, elem, hash, eq)

fun<T> removePlatform_(set: salvo.platform.std.core.set.MutSet<T>, elem: T, hash: (T) -> Long, eq: (T, T) -> Boolean): Boolean = salvo.platform.std.core.set.remove(set, elem, hash, eq)

fun<T> containsPlatform_(set: salvo.platform.std.core.set.Set<T>, elem: T, hash: (T) -> Long, eq: (T, T) -> Boolean): Boolean = salvo.platform.std.core.set.contains(set, elem, hash, eq)

fun<T> sizePlatform_(set: salvo.platform.std.core.set.Set<T>): Int = salvo.platform.std.core.set.size(set)

fun<T> toStr(set: salvo.platform.std.core.set.Set<T>, toStr: (T) -> String): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>("{"))
    var i: Int = 0
    for (x in salvo.platform.std.core.set.each(set)) {
        if ((i > 0)) {
            salvo.std.core.string.appendPlatform_(out, ", ")
        }
        salvo.std.core.string.appendPlatform_(out, toStr(x))
        i = (i + 1)
    }
    salvo.std.core.string.appendPlatform_(out, "}")
    return out.toString()
}

fun<T> eq(a: salvo.platform.std.core.set.Set<T>, b: salvo.platform.std.core.set.Set<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): Boolean {
    if ((salvo.std.core.set.sizePlatform_(a) != salvo.std.core.set.sizePlatform_(b))) {
        return false
    }
    for (x in salvo.platform.std.core.set.each(a)) {
        if (!(salvo.std.core.set.containsPlatform_(b, x, hash, eq))) {
            return false
        }
    }
    return true
}

fun<T> hash(value: salvo.platform.std.core.set.Set<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): Long {
    var h: Long = 0L
    for (x in salvo.platform.std.core.set.each(value)) {
        h = (h + hash(x))
    }
    return h
}

fun<T> toListPlatform_(set: salvo.platform.std.core.set.Set<T>): List<T> = salvo.platform.std.core.set.toList(set)

fun<T> iter(set: salvo.platform.std.core.set.Set<T>): SetIter<T> {
    return SetIter<T>(items = salvo.std.core.set.toListPlatform_(set), at = 0)
}

data class SetIter<T>(
    var items: List<T>,
    var at: Int,
)

class __Codec_SetIter_<T>(private val __c_T_: salvo.WireCodec<T>) : salvo.WireCodec<SetIter<T>> {
    override fun enc(v: SetIter<T>, out: salvo.WireOut) {
        salvo.ListCodec(__c_T_).enc(v.items, out)
        salvo.IntCodec.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): SetIter<T> = SetIter(salvo.ListCodec(__c_T_).dec(inp), salvo.IntCodec.dec(inp))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> next(p: SetIter<T>): salvo.Union2<T, salvo.std.core.iterator.Finished> {
    val elem: T? = (salvo.someAt(p.items, p.at) as T?)
    if ((elem == null)) {
        return salvo.Union2.U2<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at + 1)
    val elem__1_: T = (salvo.unsome((elem as Any?)!!) as T)
    return salvo.Union2.U1<T, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(elem__1_))
}

