package salvo.std.core.sorted

fun<T> SortedSet_platform_(elems: MutableList<T>, cmp: (T, T) -> Int): salvo.platform.std.core.sorted.SortedSet<T> = salvo.platform.std.core.sorted.SortedSet(elems, cmp)

fun<T> Mut_SortedSet_platform_(elems: MutableList<T>, cmp: (T, T) -> Int): salvo.platform.std.core.sorted.MutSortedSet<T> = salvo.platform.std.core.sorted.Mut_SortedSet(elems, cmp)

fun<T> addPlatform_(set: salvo.platform.std.core.sorted.MutSortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean = salvo.platform.std.core.sorted.add(set, elem, cmp)

fun<T> remove__SortedSet_T_(set: salvo.platform.std.core.sorted.MutSortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean {
    return salvo.std.core.sorted.removeElemPlatform_(set, elem, cmp)
}

fun<T> removeElemPlatform_(set: salvo.platform.std.core.sorted.MutSortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean = salvo.platform.std.core.sorted.removeElem(set, elem, cmp)

fun<T> setSizePlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>): Int = salvo.platform.std.core.sorted.setSize(set)

fun<K, V> removeKeyPlatform_(map: salvo.platform.std.core.sorted.MutSortedMap<K, V>, key: K, cmp: (K, K) -> Int): V? = salvo.platform.std.core.sorted.removeKey(map, key, cmp)

fun<K, V> mapSizePlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): Int = salvo.platform.std.core.sorted.mapSize(map)

fun<T> containsPlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean = salvo.platform.std.core.sorted.contains(set, elem, cmp)

fun<T> size__SortedSet_(set: salvo.platform.std.core.sorted.SortedSet<T>): Int {
    return salvo.std.core.sorted.setSizePlatform_(set)
}

fun<T> minPlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>): T? = salvo.platform.std.core.sorted.min(set)

fun<T> maxPlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>): T? = salvo.platform.std.core.sorted.max(set)

fun<T> toListPlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>): List<T> = salvo.platform.std.core.sorted.toList(set)

fun<T> toStr__SortedSet_(set: salvo.platform.std.core.sorted.SortedSet<T>, toStr: (T) -> String): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>("{"))
    var i: Int = 0
    for (x in salvo.platform.std.core.sorted.each(set)) {
        if ((i > 0)) {
            salvo.std.core.string.appendPlatform_(out, ", ")
        }
        salvo.std.core.string.appendPlatform_(out, toStr(x))
        i = (i + 1)
    }
    salvo.std.core.string.appendPlatform_(out, "}")
    return out.toString()
}

fun<T> iter__SortedSet_(set: salvo.platform.std.core.sorted.SortedSet<T>): salvo.std.core.set.SetIter<T> {
    return salvo.std.core.set.SetIter<T>(items = salvo.std.core.sorted.toListPlatform_(set), at = 0)
}

fun<K, V> SortedMap_platform_(entries: MutableList<kotlin.Pair<K, V>>, cmp: (K, K) -> Int): salvo.platform.std.core.sorted.SortedMap<K, V> = salvo.platform.std.core.sorted.SortedMap(entries, cmp)

fun<K, V> Mut_SortedMap_platform_(entries: MutableList<kotlin.Pair<K, V>>, cmp: (K, K) -> Int): salvo.platform.std.core.sorted.MutSortedMap<K, V> = salvo.platform.std.core.sorted.Mut_SortedMap(entries, cmp)

fun<K, V> getPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, key: K, cmp: (K, K) -> Int): V? = salvo.platform.std.core.sorted.get(map, key, cmp)

fun<K, V> putPlatform_(map: salvo.platform.std.core.sorted.MutSortedMap<K, V>, key: K, value: V, cmp: (K, K) -> Int) = salvo.platform.std.core.sorted.put(map, key, value, cmp)

fun<K, V> remove__SortedMap_K_(map: salvo.platform.std.core.sorted.MutSortedMap<K, V>, key: K, cmp: (K, K) -> Int): V? {
    return salvo.std.core.sorted.removeKeyPlatform_(map, key, cmp)
}

fun<K, V> containsKeyPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, key: K, cmp: (K, K) -> Int): Boolean = salvo.platform.std.core.sorted.containsKey(map, key, cmp)

fun<K, V> size__SortedMap_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): Int {
    return salvo.std.core.sorted.mapSizePlatform_(map)
}

fun<K, V> firstKeyPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K? = salvo.platform.std.core.sorted.firstKey(map)

fun<K, V> lastKeyPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K? = salvo.platform.std.core.sorted.lastKey(map)

fun<K, V> keys(map: salvo.platform.std.core.sorted.SortedMap<K, V>): salvo.std.core.map.MapKeyIter<K> {
    return salvo.std.core.map.MapKeyIter<K>(items = salvo.std.core.sorted.keyListPlatform_(map), at = 0)
}

fun<K, V> keyListPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): List<K> = salvo.platform.std.core.sorted.keyList(map)

fun<K, V> keyAtPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, at: Int): K = salvo.platform.std.core.sorted.keyAt(map, at)

fun<K, V> valueAtPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, at: Int): V = salvo.platform.std.core.sorted.valueAt(map, at)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> toStr__SortedMap_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, toStr: (K) -> String, toStr__1: (V) -> String, cmp: (K, K) -> Int): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>("{"))
    var i: Int = 0
    val __pass__1_: SortedMapEntriesIter<K, V> = salvo.std.core.sorted.iter__SortedMap_(map)
    while (true) {
        val __step__2_: salvo.Union2<salvo.std.core.map.MapEntry<K, V>, salvo.std.core.iterator.Finished> = salvo.std.core.sorted.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: salvo.std.core.map.MapEntry<K, V> = ((__step__2_ as salvo.Union2.U1<*, *>).value as salvo.std.core.map.MapEntry<K, V>)
                val __elem__4_: salvo.std.core.map.MapEntry<K, V> = __emitted__3_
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

fun<T> eq__SortedSet_SortedSet_(a: salvo.platform.std.core.sorted.SortedSet<T>, b: salvo.platform.std.core.sorted.SortedSet<T>, cmp: (T, T) -> Int): Boolean {
    if ((salvo.std.core.sorted.size__SortedSet_(a) != salvo.std.core.sorted.size__SortedSet_(b))) {
        return false
    }
    for (x in salvo.platform.std.core.sorted.each(a)) {
        if (!(salvo.std.core.sorted.containsPlatform_(b, x, cmp))) {
            return false
        }
    }
    return true
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> eq__SortedMap_SortedMap_(a: salvo.platform.std.core.sorted.SortedMap<K, V>, b: salvo.platform.std.core.sorted.SortedMap<K, V>, eq: (V, V) -> Boolean, cmp: (K, K) -> Int): Boolean {
    if ((salvo.std.core.sorted.size__SortedMap_(a) != salvo.std.core.sorted.size__SortedMap_(b))) {
        return false
    }
    val __pass__1_: SortedMapEntriesIter<K, V> = salvo.std.core.sorted.iter__SortedMap_(a)
    while (true) {
        val __step__2_: salvo.Union2<salvo.std.core.map.MapEntry<K, V>, salvo.std.core.iterator.Finished> = salvo.std.core.sorted.next(__pass__1_)
        when {
            (__step__2_ is salvo.Union2.U1<*, *>) -> {
                val __emitted__3_: salvo.std.core.map.MapEntry<K, V> = ((__step__2_ as salvo.Union2.U1<*, *>).value as salvo.std.core.map.MapEntry<K, V>)
                val __elem__4_: salvo.std.core.map.MapEntry<K, V> = __emitted__3_
                val key: K = __elem__4_.key
                val value: V = __elem__4_.value
                val theirs: V? = salvo.std.core.sorted.getPlatform_(b, key, cmp)
                if ((theirs == null)) {
                    return false
                }
                val theirs__5_: V = (salvo.unsome((theirs as Any?)!!) as V)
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

fun<K, V> iter__SortedMap_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): SortedMapEntriesIter<K, V> {
    return SortedMapEntriesIter<K, V>(map = map, at = 0)
}

data class SortedMapEntriesIter<K, V>(
    var map: salvo.platform.std.core.sorted.SortedMap<K, V>,
    var at: Int,
)

fun<K, V> next(p: SortedMapEntriesIter<K, V>): salvo.Union2<salvo.std.core.map.MapEntry<K, V>, salvo.std.core.iterator.Finished> {
    if ((p.at >= salvo.std.core.sorted.mapSizePlatform_(p.map))) {
        return salvo.Union2.U2<salvo.std.core.map.MapEntry<K, V>, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    val here: Int = p.at
    p.at = (p.at + 1)
    return salvo.Union2.U1<salvo.std.core.map.MapEntry<K, V>, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(salvo.std.core.map.MapEntry<K, V>(key = salvo.std.core.sorted.keyAtPlatform_(p.map, here), value = salvo.std.core.sorted.valueAtPlatform_(p.map, here))))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> min(set: salvo.platform.std.core.sorted.SortedSet<T>): T {
    return kotlin.run {
        val __pick1_: T? = salvo.std.core.sorted.minPlatform_(set)
        when {
            (__pick1_ != null) -> {
                val __pick1__1_: T = (salvo.unsome((__pick1_ as Any?)!!) as T)
                __pick1__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:468:28")
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> max(set: salvo.platform.std.core.sorted.SortedSet<T>): T {
    return kotlin.run {
        val __pick2_: T? = salvo.std.core.sorted.maxPlatform_(set)
        when {
            (__pick2_ != null) -> {
                val __pick2__1_: T = (salvo.unsome((__pick2_ as Any?)!!) as T)
                __pick2__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:473:28")
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> firstKey(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K {
    return kotlin.run {
        val __pick3_: K? = salvo.std.core.sorted.firstKeyPlatform_(map)
        when {
            (__pick3_ != null) -> {
                val __pick3__1_: K = (salvo.unsome((__pick3_ as Any?)!!) as K)
                __pick3__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:478:34")
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> lastKey(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K {
    return kotlin.run {
        val __pick4_: K? = salvo.std.core.sorted.lastKeyPlatform_(map)
        when {
            (__pick4_ != null) -> {
                val __pick4__1_: K = (salvo.unsome((__pick4_ as Any?)!!) as K)
                __pick4__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:483:33")
            }
        }
    }
}

