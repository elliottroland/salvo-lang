package salvo.std.core.sorted

fun<T> SortedSet_new_platform_(elems: MutableList<T>, cmp: (T, T) -> Int): salvo.platform.std.core.sorted.SortedSet<T> = salvo.platform.std.core.sorted.SortedSet_new(elems, cmp)

fun<T> SortedSet_Mut_new_platform_(elems: MutableList<T>, cmp: (T, T) -> Int): salvo.platform.std.core.sorted.MutSortedSet<T> = salvo.platform.std.core.sorted.SortedSet_Mut_new(elems, cmp)

fun<T> addPlatform_(set: salvo.platform.std.core.sorted.MutSortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean = salvo.platform.std.core.sorted.add(set, elem, cmp)

fun<T> SortedSet_remove(set: salvo.platform.std.core.sorted.MutSortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean {
    return salvo.std.core.sorted.removeElemPlatform_(set, elem, cmp)
}

fun<T> removeElemPlatform_(set: salvo.platform.std.core.sorted.MutSortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean = salvo.platform.std.core.sorted.removeElem(set, elem, cmp)

fun<T> setSizePlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>): Int = salvo.platform.std.core.sorted.setSize(set)

fun<K, V> removeKeyPlatform_(map: salvo.platform.std.core.sorted.MutSortedMap<K, V>, key: K, cmp: (K, K) -> Int): V? = salvo.platform.std.core.sorted.removeKey(map, key, cmp)

fun<K, V> mapSizePlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): Int = salvo.platform.std.core.sorted.mapSize(map)

fun<T> containsPlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>, elem: T, cmp: (T, T) -> Int): Boolean = salvo.platform.std.core.sorted.contains(set, elem, cmp)

fun<T> SortedSet_size(set: salvo.platform.std.core.sorted.SortedSet<T>): Int {
    return salvo.std.core.sorted.setSizePlatform_(set)
}

fun<T> SortedSet_min_platform_(set: salvo.platform.std.core.sorted.SortedSet<T>): T? = salvo.platform.std.core.sorted.SortedSet_min(set)

fun<T> SortedSet_max_platform_(set: salvo.platform.std.core.sorted.SortedSet<T>): T? = salvo.platform.std.core.sorted.SortedSet_max(set)

fun<T> toListPlatform_(set: salvo.platform.std.core.sorted.SortedSet<T>): List<T> = salvo.platform.std.core.sorted.toList(set)

fun<T> SortedSet_to_str(set: salvo.platform.std.core.sorted.SortedSet<T>, toStr: (T) -> String): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Str_Mut_new(mutableListOf<String>("{"))
    var i: Int = 0
    for (x in salvo.platform.std.core.sorted.each(set)) {
        if ((i > 0)) {
            salvo.std.core.string.Str_append_platform_(out, ", ")
        }
        salvo.std.core.string.Str_append_platform_(out, toStr(x))
        i = (i + 1)
    }
    salvo.std.core.string.Str_append_platform_(out, "}")
    return out.toString()
}

fun<T> SortedSet_iter(set: salvo.platform.std.core.sorted.SortedSet<T>): salvo.std.core.set.SetIter<T> {
    return salvo.std.core.set.SetIter<T>(items = salvo.std.core.sorted.toListPlatform_(set), at = 0)
}

fun<K, V> SortedMap_new_platform_(entries: MutableList<kotlin.Pair<K, V>>, cmp: (K, K) -> Int): salvo.platform.std.core.sorted.SortedMap<K, V> = salvo.platform.std.core.sorted.SortedMap_new(entries, cmp)

fun<K, V> SortedMap_Mut_new_platform_(entries: MutableList<kotlin.Pair<K, V>>, cmp: (K, K) -> Int): salvo.platform.std.core.sorted.MutSortedMap<K, V> = salvo.platform.std.core.sorted.SortedMap_Mut_new(entries, cmp)

fun<K, V> getPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, key: K, cmp: (K, K) -> Int): V? = salvo.platform.std.core.sorted.get(map, key, cmp)

fun<K, V> putPlatform_(map: salvo.platform.std.core.sorted.MutSortedMap<K, V>, key: K, value: V, cmp: (K, K) -> Int) = salvo.platform.std.core.sorted.put(map, key, value, cmp)

fun<K, V> SortedMap_remove(map: salvo.platform.std.core.sorted.MutSortedMap<K, V>, key: K, cmp: (K, K) -> Int): V? {
    return salvo.std.core.sorted.removeKeyPlatform_(map, key, cmp)
}

fun<K, V> containsKeyPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, key: K, cmp: (K, K) -> Int): Boolean = salvo.platform.std.core.sorted.containsKey(map, key, cmp)

fun<K, V> SortedMap_size(map: salvo.platform.std.core.sorted.SortedMap<K, V>): Int {
    return salvo.std.core.sorted.mapSizePlatform_(map)
}

fun<K, V> SortedMap_first_key_platform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K? = salvo.platform.std.core.sorted.SortedMap_first_key(map)

fun<K, V> SortedMap_last_key_platform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K? = salvo.platform.std.core.sorted.SortedMap_last_key(map)

fun<K, V> keys(map: salvo.platform.std.core.sorted.SortedMap<K, V>): salvo.std.core.map.MapKeyIter<K> {
    return salvo.std.core.map.MapKeyIter<K>(items = salvo.std.core.sorted.keyListPlatform_(map), at = 0)
}

fun<K, V> keyListPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): List<K> = salvo.platform.std.core.sorted.keyList(map)

fun<K, V> keyAtPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, at: Int): K = salvo.platform.std.core.sorted.keyAt(map, at)

fun<K, V> valueAtPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, at: Int): V = salvo.platform.std.core.sorted.valueAt(map, at)

fun<K, V> SortedMap_to_str(map: salvo.platform.std.core.sorted.SortedMap<K, V>, toStr: (K) -> String, toStr__1: (V) -> String, cmp: (K, K) -> Int): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Str_Mut_new(mutableListOf<String>("{"))
    var i: Int = 0
    val __pass__1_: SortedMapEntriesIter<K, V> = salvo.std.core.sorted.SortedMap_iter(map)
    while (true) {
        val __step__2_: salvo.std.core.map.MapEntry<K, V>? = salvo.std.core.sorted.next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: salvo.std.core.map.MapEntry<K, V> = __step__2_!!
                val __elem__4_: salvo.std.core.map.MapEntry<K, V> = __emitted__3_
                val key: K = __elem__4_.key
                val value: V = __elem__4_.value
                if ((i > 0)) {
                    salvo.std.core.string.Str_append_platform_(out, ", ")
                }
                salvo.std.core.string.Str_append_platform_(out, toStr(key))
                salvo.std.core.string.Str_append_platform_(out, ": ")
                salvo.std.core.string.Str_append_platform_(out, toStr__1(value))
                i = (i + 1)
            }
            else -> {
                break
            }
        }
    }
    salvo.std.core.string.Str_append_platform_(out, "}")
    return out.toString()
}

fun<T> SortedSet_eq(a: salvo.platform.std.core.sorted.SortedSet<T>, b: salvo.platform.std.core.sorted.SortedSet<T>, cmp: (T, T) -> Int): Boolean {
    if ((salvo.std.core.sorted.SortedSet_size(a) != salvo.std.core.sorted.SortedSet_size(b))) {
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
fun<K, V> SortedMap_eq(a: salvo.platform.std.core.sorted.SortedMap<K, V>, b: salvo.platform.std.core.sorted.SortedMap<K, V>, eq: (V, V) -> Boolean, cmp: (K, K) -> Int): Boolean {
    if ((salvo.std.core.sorted.SortedMap_size(a) != salvo.std.core.sorted.SortedMap_size(b))) {
        return false
    }
    val __pass__1_: SortedMapEntriesIter<K, V> = salvo.std.core.sorted.SortedMap_iter(a)
    while (true) {
        val __step__2_: salvo.std.core.map.MapEntry<K, V>? = salvo.std.core.sorted.next(__pass__1_)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: salvo.std.core.map.MapEntry<K, V> = __step__2_!!
                val __elem__4_: salvo.std.core.map.MapEntry<K, V> = __emitted__3_
                val key: K = __elem__4_.key
                val value: V = __elem__4_.value
                val theirs: V? = salvo.std.core.sorted.getPlatform_(b, key, cmp)
                if ((theirs == null)) {
                    return false
                }
                val t: V = (salvo.unsome((theirs as Any?)!!) as V)
                if (!(eq(value, t))) {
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

fun<K, V> SortedMap_iter(map: salvo.platform.std.core.sorted.SortedMap<K, V>): SortedMapEntriesIter<K, V> {
    return SortedMapEntriesIter<K, V>(map = map, at = 0)
}

data class SortedMapEntriesIter<K, V>(
    var map: salvo.platform.std.core.sorted.SortedMap<K, V>,
    var at: Int,
)

fun<K, V> next(p: SortedMapEntriesIter<K, V>): salvo.std.core.map.MapEntry<K, V>? {
    if ((p.at >= salvo.std.core.sorted.mapSizePlatform_(p.map))) {
        return null
    }
    val here: Int = p.at
    p.at = (p.at + 1)
    return salvo.std.core.map.MapEntry<K, V>(key = salvo.std.core.sorted.keyAtPlatform_(p.map, here), value = salvo.std.core.sorted.valueAtPlatform_(p.map, here))
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> NonEmpty_min(set: salvo.platform.std.core.sorted.SortedSet<T>): T {
    return kotlin.run {
        val __pick1_: T? = salvo.std.core.sorted.SortedSet_min_platform_(set)
        when {
            (__pick1_ != null) -> {
                val __kept1_: T = (salvo.unsome((__pick1_ as Any?)!!) as T)
                __kept1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:456:34")
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T> NonEmpty_max(set: salvo.platform.std.core.sorted.SortedSet<T>): T {
    return kotlin.run {
        val __pick2_: T? = salvo.std.core.sorted.SortedSet_max_platform_(set)
        when {
            (__pick2_ != null) -> {
                val __kept2_: T = (salvo.unsome((__pick2_ as Any?)!!) as T)
                __kept2_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:461:34")
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> NonEmpty_first_key(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K {
    return kotlin.run {
        val __pick3_: K? = salvo.std.core.sorted.SortedMap_first_key_platform_(map)
        when {
            (__pick3_ != null) -> {
                val __kept3_: K = (salvo.unsome((__pick3_ as Any?)!!) as K)
                __kept3_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:466:40")
            }
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<K, V> NonEmpty_last_key(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K {
    return kotlin.run {
        val __pick4_: K? = salvo.std.core.sorted.SortedMap_last_key_platform_(map)
        when {
            (__pick4_ != null) -> {
                val __kept4_: K = (salvo.unsome((__pick4_ as Any?)!!) as K)
                __kept4_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:471:39")
            }
        }
    }
}

