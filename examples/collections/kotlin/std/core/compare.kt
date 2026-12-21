package salvo.std.core.compare

fun<T> List_hash(value: List<T>, hash: (T) -> Long): Long {
    var h: Long = 7L
    for (x in salvo.platform.std.core.list.each(value)) {
        h = salvo.std.core.compare.mixHash(h, hash(x))
    }
    return h
}

fun<A, B> Tuple2_hash(value: kotlin.Pair<A, B>, hash: (A) -> Long, hash__1: (B) -> Long): Long {
    return salvo.std.core.compare.mixHash(salvo.std.core.compare.mixHash(7L, hash(value.first)), hash__1(value.second))
}

fun<A, B, C> Tuple3_hash(value: kotlin.Triple<A, B, C>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long): Long {
    return salvo.std.core.compare.mixHash(salvo.std.core.compare.mixHash(salvo.std.core.compare.mixHash(7L, hash(value.first)), hash__1(value.second)), hash__2(value.third))
}

fun<A, B, C, D> Tuple4_hash(value: salvo.Tuple4<A, B, C, D>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long, hash__3: (D) -> Long): Long {
    var h: Long = 7L
    h = salvo.std.core.compare.mixHash(h, hash(value.first))
    h = salvo.std.core.compare.mixHash(h, hash__1(value.second))
    h = salvo.std.core.compare.mixHash(h, hash__2(value.third))
    h = salvo.std.core.compare.mixHash(h, hash__3(value.v3))
    return h
}

fun<A, B, C, D, E> Tuple5_hash(value: salvo.Tuple5<A, B, C, D, E>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long, hash__3: (D) -> Long, hash__4: (E) -> Long): Long {
    var h: Long = 7L
    h = salvo.std.core.compare.mixHash(h, hash(value.first))
    h = salvo.std.core.compare.mixHash(h, hash__1(value.second))
    h = salvo.std.core.compare.mixHash(h, hash__2(value.third))
    h = salvo.std.core.compare.mixHash(h, hash__3(value.v3))
    h = salvo.std.core.compare.mixHash(h, hash__4(value.v4))
    return h
}

fun<A, B, C, D, E, F> Tuple6_hash(value: salvo.Tuple6<A, B, C, D, E, F>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long, hash__3: (D) -> Long, hash__4: (E) -> Long, hash__5: (F) -> Long): Long {
    var h: Long = 7L
    h = salvo.std.core.compare.mixHash(h, hash(value.first))
    h = salvo.std.core.compare.mixHash(h, hash__1(value.second))
    h = salvo.std.core.compare.mixHash(h, hash__2(value.third))
    h = salvo.std.core.compare.mixHash(h, hash__3(value.v3))
    h = salvo.std.core.compare.mixHash(h, hash__4(value.v4))
    h = salvo.std.core.compare.mixHash(h, hash__5(value.v5))
    return h
}

fun mixHash(seed: Long, value: Long): Long {
    return ((seed * 31L) + value)
}

