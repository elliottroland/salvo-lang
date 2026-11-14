package salvo.std.core.sorted

import salvo.*

fun<T> SortedSet_platform_(elems: Array<T>, cmp: (T, T) -> Int): salvo.platform.std.core.sorted.SortedSet<T> = salvo.platform.std.core.sorted.SortedSet(elems, cmp)

fun<T> Mut_SortedSet_platform_(elems: Array<T>, cmp: (T, T) -> Int): salvo.platform.std.core.sorted.MutSortedSet<T> = salvo.platform.std.core.sorted.Mut_SortedSet(elems, cmp)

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
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(arrayOf<String>("{"))
    var i: Int = 0
    for (x in salvo.platform.std.core.sorted.eachSortedSet(set)) {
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

fun<K, V> SortedMap_platform_(entries: Array<kotlin.Pair<K, V>>, cmp: (K, K) -> Int): salvo.platform.std.core.sorted.SortedMap<K, V> = salvo.platform.std.core.sorted.SortedMap(entries, cmp)

fun<K, V> Mut_SortedMap_platform_(entries: Array<kotlin.Pair<K, V>>, cmp: (K, K) -> Int): salvo.platform.std.core.sorted.MutSortedMap<K, V> = salvo.platform.std.core.sorted.Mut_SortedMap(entries, cmp)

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

fun<K, V> keysPlatform_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): List<K> = salvo.platform.std.core.sorted.keys(map)

fun<K, V> toStr__SortedMap_(map: salvo.platform.std.core.sorted.SortedMap<K, V>, toStr: (K) -> String, toStr__1: (V) -> String, cmp: (K, K) -> Int): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(arrayOf<String>("{"))
    var i: Int = 0
    for (k in salvo.platform.std.core.sorted.eachSortedMap(map)) {
        if ((i > 0)) {
            salvo.std.core.string.appendPlatform_(out, ", ")
        }
        salvo.std.core.string.appendPlatform_(out, toStr(k))
        salvo.std.core.string.appendPlatform_(out, ": ")
        salvo.std.core.string.appendPlatform_(out, toStr__1(kotlin.run {
            val __pick1_: V? = salvo.std.core.sorted.getPlatform_(map, k, cmp)
            when {
                (__pick1_ != null) -> {
                    val __pick1__1_: V = __pick1_!!
                    __pick1__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.sorted:315:43")
                }
            }
        }))
        i = (i + 1)
    }
    salvo.std.core.string.appendPlatform_(out, "}")
    return out.toString()
}

fun<T> eq__SortedSet_SortedSet_(a: salvo.platform.std.core.sorted.SortedSet<T>, b: salvo.platform.std.core.sorted.SortedSet<T>, cmp: (T, T) -> Int): Boolean {
    if ((salvo.std.core.sorted.size__SortedSet_(a) != salvo.std.core.sorted.size__SortedSet_(b))) {
        return false
    }
    for (x in salvo.platform.std.core.sorted.eachSortedSet(a)) {
        if (!(salvo.std.core.sorted.containsPlatform_(b, x, cmp))) {
            return false
        }
    }
    return true
}

fun<K, V> eq__SortedMap_SortedMap_(a: salvo.platform.std.core.sorted.SortedMap<K, V>, b: salvo.platform.std.core.sorted.SortedMap<K, V>, eq: (V, V) -> Boolean, cmp: (K, K) -> Int): Boolean {
    if ((salvo.std.core.sorted.size__SortedMap_(a) != salvo.std.core.sorted.size__SortedMap_(b))) {
        return false
    }
    for (k in salvo.platform.std.core.sorted.eachSortedMap(a)) {
        val theirs: V? = salvo.std.core.sorted.getPlatform_(b, k, cmp)
        if ((theirs == null)) {
            return false
        }
        val theirs__2_: V = theirs!!
        if (!(eq(kotlin.run {
            val __pick2_: V? = salvo.std.core.sorted.getPlatform_(a, k, cmp)
            when {
                (__pick2_ != null) -> {
                    val __pick2__1_: V = __pick2_!!
                    __pick2__1_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at std.core.sorted:352:29")
                }
            }
        }, theirs__2_))) {
            return false
        }
    }
    return true
}

fun<K, V> iter__SortedMap_(map: salvo.platform.std.core.sorted.SortedMap<K, V>): salvo.std.core.map.MapKeyIter<K> {
    return salvo.std.core.map.MapKeyIter<K>(items = salvo.std.core.sorted.keysPlatform_(map), at = 0)
}

fun<T> min(set: salvo.platform.std.core.sorted.SortedSet<T>): T {
    return kotlin.run {
        val __pick3_: T? = salvo.std.core.sorted.minPlatform_(set)
        when {
            (__pick3_ != null) -> {
                val __pick3__1_: T = __pick3_!!
                __pick3__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:403:28")
            }
        }
    }
}

fun<T> max(set: salvo.platform.std.core.sorted.SortedSet<T>): T {
    return kotlin.run {
        val __pick4_: T? = salvo.std.core.sorted.maxPlatform_(set)
        when {
            (__pick4_ != null) -> {
                val __pick4__1_: T = __pick4_!!
                __pick4__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:408:28")
            }
        }
    }
}

fun<K, V> firstKey(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K {
    return kotlin.run {
        val __pick5_: K? = salvo.std.core.sorted.firstKeyPlatform_(map)
        when {
            (__pick5_ != null) -> {
                val __pick5__1_: K = __pick5_!!
                __pick5__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:413:34")
            }
        }
    }
}

fun<K, V> lastKey(map: salvo.platform.std.core.sorted.SortedMap<K, V>): K {
    return kotlin.run {
        val __pick6_: K? = salvo.std.core.sorted.lastKeyPlatform_(map)
        when {
            (__pick6_ != null) -> {
                val __pick6__1_: K = __pick6_!!
                __pick6__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.sorted:418:33")
            }
        }
    }
}

