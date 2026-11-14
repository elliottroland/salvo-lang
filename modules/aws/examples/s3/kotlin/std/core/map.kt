package salvo.std.core.map

fun<K, V> Map_platform_(entries: Array<kotlin.Pair<K, V>>, hash: (K) -> Long, eq: (K, K) -> Boolean): salvo.platform.std.core.map.Map<K, V> = salvo.platform.std.core.map.Map(entries, hash, eq)

fun<K, V> Mut_Map_platform_(entries: Array<kotlin.Pair<K, V>>, hash: (K) -> Long, eq: (K, K) -> Boolean): salvo.platform.std.core.map.MutMap<K, V> = salvo.platform.std.core.map.Mut_Map(entries, hash, eq)

fun<K, V, E> mapByPlatform_(e_: E, size: Int, init: (E, Int) -> kotlin.Pair<K, V>, hash: (K) -> Long, eq: (K, K) -> Boolean): salvo.platform.std.core.map.Map<K, V> = salvo.platform.std.core.map.mapBy(size, { __x0_ -> init(e_, __x0_) }, hash, eq)

fun<K, V, E> mutMapByPlatform_(e_: E, size: Int, init: (E, Int) -> kotlin.Pair<K, V>, hash: (K) -> Long, eq: (K, K) -> Boolean): salvo.platform.std.core.map.MutMap<K, V> = salvo.platform.std.core.map.mutMapBy(size, { __x0_ -> init(e_, __x0_) }, hash, eq)

fun<K, V> toMapPlatform_(pairs: List<kotlin.Pair<K, V>>, hash: (K) -> Long, eq: (K, K) -> Boolean): salvo.platform.std.core.map.Map<K, V> = salvo.platform.std.core.map.toMap(pairs, hash, eq)

fun<T, K, V, E> toMap(e_: E, items: List<T>, entry: (E, T) -> kotlin.Pair<K, V>, hash: (K) -> Long, eq: (K, K) -> Boolean): salvo.platform.std.core.map.Map<K, V> {
    val map: salvo.platform.std.core.map.MutMap<K, V> = salvo.std.core.map.Mut_Map_platform_(arrayOf<kotlin.Pair<K, V>>(), hash, eq)
    for (x in salvo.platform.std.core.list.each(items)) {
        val __destructured__1_: kotlin.Pair<K, V> = entry(e_, x)
        val k: K = __destructured__1_.first
        val v: V = __destructured__1_.second
        salvo.std.core.map.putPlatform_(map, k, v, hash, eq)
    }
    return map
}

fun<K, V> getPlatform_(map: salvo.platform.std.core.map.Map<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): V? = salvo.platform.std.core.map.get(map, key, hash, eq)

fun<K, V> atPlatform_(map: salvo.platform.std.core.map.Map<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): V? = salvo.platform.std.core.map.at(map, key, hash, eq)

fun<K, V> putPlatform_(map: salvo.platform.std.core.map.MutMap<K, V>, key: K, value: V, hash: (K) -> Long, eq: (K, K) -> Boolean) = salvo.platform.std.core.map.put(map, key, value, hash, eq)

fun<K, V> replacePlatform_(map: salvo.platform.std.core.map.MutMap<K, V>, key: K, value: V, hash: (K) -> Long, eq: (K, K) -> Boolean): V? = salvo.platform.std.core.map.replace(map, key, value, hash, eq)

fun<K, V> removePlatform_(map: salvo.platform.std.core.map.MutMap<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): V? = salvo.platform.std.core.map.remove(map, key, hash, eq)

fun<K, V> containsKeyPlatform_(map: salvo.platform.std.core.map.Map<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): Boolean = salvo.platform.std.core.map.containsKey(map, key, hash, eq)

fun<K, V> KeyOf_qualifies_(key: K, map: salvo.platform.std.core.map.Map<K, V>, hash: (K) -> Long, eq: (K, K) -> Boolean): Boolean {
    return salvo.std.core.map.containsKeyPlatform_(map, key, hash, eq)
}

fun<K, V> getPresentPlatform_(map: salvo.platform.std.core.map.Map<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): V = salvo.platform.std.core.map.getPresent(map, key, hash, eq)

fun<K, V> get(map: salvo.platform.std.core.map.Map<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): V {
    return salvo.std.core.map.getPresentPlatform_(map, key, hash, eq)
}

fun<K, V> at(map: salvo.platform.std.core.map.Map<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): V {
    return salvo.std.core.map.atPresentPlatform_(map, key, hash, eq)
}

fun<K, V> atPresentPlatform_(map: salvo.platform.std.core.map.Map<K, V>, key: K, hash: (K) -> Long, eq: (K, K) -> Boolean): V = salvo.platform.std.core.map.atPresent(map, key, hash, eq)

fun<K, V> sizePlatform_(map: salvo.platform.std.core.map.Map<K, V>): Int = salvo.platform.std.core.map.size(map)

fun<K, V, E> drain(e_: E, map: salvo.platform.std.core.map.Map<K, V>, each: (E, V) -> Unit) {
    salvo.std.core.list.drain(e_, salvo.std.core.map.intoValuesPlatform_(map), each)
}

fun<K, V> intoValuesPlatform_(map: salvo.platform.std.core.map.Map<K, V>): List<V> = salvo.platform.std.core.map.intoValues(map)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> toStr(map: salvo.platform.std.core.map.Map<K, V>, toStr: (K) -> String, toStr__1: (V) -> String, hash: (K) -> Long, eq: (K, K) -> Boolean): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(arrayOf<String>("{"))
    var i: Int = 0
    val __pass__1_: MapEntriesIter<K, V> = salvo.std.core.map.iter(map)
    while (true) {
        val __step__2_: salvo.Union2<MapEntry<K, V>, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapEntriesIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: MapEntry<K, V> = ((__step__2_ as salvo.Union2.U1<*, *>).value as MapEntry<K, V>)
                val __elem__4_: MapEntry<K, V> = __emitted__3_
                val key: K = __elem__4_.key
                val value: V = __elem__4_.value
                if ((i > 0)) {
                    salvo.std.core.string.appendPlatform_(out, ", ")
                }
                salvo.std.core.string.appendPlatform_(out, toStr(key))
                salvo.std.core.string.appendPlatform_(out, ": ")
                salvo.std.core.string.appendPlatform_(out, toStr__1(value))
                i = (i + 1)
            }
            else -> {
                break
            }
        }
    }
    salvo.std.core.string.appendPlatform_(out, "}")
    return out.toString()
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> eq(a: salvo.platform.std.core.map.Map<K, V>, b: salvo.platform.std.core.map.Map<K, V>, eq: (V, V) -> Boolean, hash: (K) -> Long, eq__1: (K, K) -> Boolean): Boolean {
    if ((salvo.std.core.map.sizePlatform_(a) != salvo.std.core.map.sizePlatform_(b))) {
        return false
    }
    val __pass__1_: MapEntriesIter<K, V> = salvo.std.core.map.iter(a)
    while (true) {
        val __step__2_: salvo.Union2<MapEntry<K, V>, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapEntriesIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: MapEntry<K, V> = ((__step__2_ as salvo.Union2.U1<*, *>).value as MapEntry<K, V>)
                val __elem__4_: MapEntry<K, V> = __emitted__3_
                val key: K = __elem__4_.key
                val value: V = __elem__4_.value
                val theirs: V? = salvo.std.core.map.getPlatform_(b, key, hash, eq__1)
                if ((theirs == null)) {
                    return false
                }
                val theirs__5_: V = theirs!!
                if (!(eq(value, theirs__5_))) {
                    return false
                }
            }
            else -> {
                break
            }
        }
    }
    return true
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> hash(value: salvo.platform.std.core.map.Map<K, V>, hash: (V) -> Long, hash__1: (K) -> Long, eq: (K, K) -> Boolean): Long {
    var h: Long = 0L
    val __pass__1_: MapEntriesIter<K, V> = salvo.std.core.map.iter(value)
    while (true) {
        val __step__2_: salvo.Union2<MapEntry<K, V>, salvo.std.core.iterator.Finished> = salvo.std.core.map.next__MapEntriesIter_(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: MapEntry<K, V> = ((__step__2_ as salvo.Union2.U1<*, *>).value as MapEntry<K, V>)
                val entry: MapEntry<K, V> = __emitted__3_
                h = (h + salvo.std.core.compare.mixHash(hash__1(entry.key), hash(entry.value)))
            }
            else -> {
                break
            }
        }
    }
    return h
}

fun<K, V> keys(map: salvo.platform.std.core.map.Map<K, V>): MapKeyIter<K> {
    return MapKeyIter<K>(items = salvo.std.core.map.keyListPlatform_(map), at = 0)
}

fun<K, V> keyListPlatform_(map: salvo.platform.std.core.map.Map<K, V>): List<K> = salvo.platform.std.core.map.keyList(map)

data class MapKeyIter<K>(
    var items: List<K>,
    var at: Int,
)

class __Codec_MapKeyIter_<K>(private val __c_K_: salvo.WireCodec<K>) : salvo.WireCodec<MapKeyIter<K>> {
    override fun enc(v: MapKeyIter<K>, out: salvo.WireOut) {
        salvo.ListCodec(__c_K_).enc(v.items, out)
        salvo.IntCodec.enc(v.at, out)
    }
    override fun dec(inp: salvo.WireIn): MapKeyIter<K> = MapKeyIter(salvo.ListCodec(__c_K_).dec(inp), salvo.IntCodec.dec(inp))
}

fun<K> next__MapKeyIter_(p: MapKeyIter<K>): salvo.Union2<K, salvo.std.core.iterator.Finished> {
    val key: K? = p.items.getOrNull(p.at)
    if ((key == null)) {
        return salvo.Union2.U2<K, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at + 1)
    val key__1_: K = key!!
    return salvo.Union2.U1<K, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(key__1_))
}

fun<K, V> slotCountPlatform_(map: salvo.platform.std.core.map.Map<K, V>): Int = salvo.platform.std.core.map.slotCount(map)

fun<K, V> keyAtPlatform_(map: salvo.platform.std.core.map.Map<K, V>, at: Int): K? = salvo.platform.std.core.map.keyAt(map, at)

fun<K, V> valueAtPlatform_(map: salvo.platform.std.core.map.Map<K, V>, at: Int): V = salvo.platform.std.core.map.valueAt(map, at)

data class MapEntry<K, V>(
    val key: K,
    val value: V,
)

fun<K, V> iter(map: salvo.platform.std.core.map.Map<K, V>): MapEntriesIter<K, V> {
    return MapEntriesIter<K, V>(map = map, at = 0)
}

data class MapEntriesIter<K, V>(
    var map: salvo.platform.std.core.map.Map<K, V>,
    var at: Int,
)

fun<K, V> next__MapEntriesIter_(p: MapEntriesIter<K, V>): salvo.Union2<MapEntry<K, V>, salvo.std.core.iterator.Finished> {
    while (true) {
        if (!((p.at < salvo.std.core.map.slotCountPlatform_(p.map)))) {
            break
        }
        val here: Int = p.at
        p.at = (p.at + 1)
        val key: K? = salvo.std.core.map.keyAtPlatform_(p.map, here)
        if (!((key == null))) {
            val value: V = salvo.std.core.map.valueAtPlatform_(p.map, here)
            val key__1_: K = key!!
            return salvo.Union2.U1<MapEntry<K, V>, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(MapEntry<K, V>(key = key__1_, value = value)))
        }
    }
    return salvo.Union2.U2<MapEntry<K, V>, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
}

fun<K, V> values(map: salvo.platform.std.core.map.Map<K, V>): MapValuesIter<K, V> {
    return MapValuesIter<K, V>(map = map, at = 0)
}

data class MapValuesIter<K, V>(
    var map: salvo.platform.std.core.map.Map<K, V>,
    var at: Int,
)

fun<K, V> next__MapValuesIter_(p: MapValuesIter<K, V>): salvo.Union2<V, salvo.std.core.iterator.Finished> {
    while (true) {
        if (!((p.at < salvo.std.core.map.slotCountPlatform_(p.map)))) {
            break
        }
        val here: Int = p.at
        p.at = (p.at + 1)
        if (!((salvo.std.core.map.keyAtPlatform_(p.map, here) == null))) {
            val value: V = salvo.std.core.map.valueAtPlatform_(p.map, here)
            return salvo.Union2.U1<V, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(value))
        }
    }
    return salvo.Union2.U2<V, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
}

