package salvo.std.core.compare

fun<T> hash__List_(value: List<T>, hash: (T) -> Long): Long {
    var h: Long = 7L
    for (x in salvo.platform.std.core.list.each(value)) {
        h = salvo.std.core.compare.mixHash(h, hash(x))
    }
    return h
}

fun<T> hash__TOpt_(value: T?, hash: (T) -> Long): Long {
    if ((value == null)) {
        return 0L
    }
    val value__1_: T = value!!
    return hash(value__1_)
}

fun<A, B> hash__TupleAB_(value: kotlin.Pair<A, B>, hash: (A) -> Long, hash__1: (B) -> Long): Long {
    return salvo.std.core.compare.mixHash(salvo.std.core.compare.mixHash(7L, hash(value.first)), hash__1(value.second))
}

fun<A, B, C> hash__TupleABC_(value: kotlin.Triple<A, B, C>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long): Long {
    return salvo.std.core.compare.mixHash(salvo.std.core.compare.mixHash(salvo.std.core.compare.mixHash(7L, hash(value.first)), hash__1(value.second)), hash__2(value.third))
}

fun<A, B, C, D> hash__TupleABCD_(value: salvo.Tuple4<A, B, C, D>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long, hash__3: (D) -> Long): Long {
    var h: Long = 7L
    h = salvo.std.core.compare.mixHash(h, hash(value.first))
    h = salvo.std.core.compare.mixHash(h, hash__1(value.second))
    h = salvo.std.core.compare.mixHash(h, hash__2(value.third))
    h = salvo.std.core.compare.mixHash(h, hash__3(value.v3))
    return h
}

fun<A, B, C, D, E> hash__TupleABCDE_(value: salvo.Tuple5<A, B, C, D, E>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long, hash__3: (D) -> Long, hash__4: (E) -> Long): Long {
    var h: Long = 7L
    h = salvo.std.core.compare.mixHash(h, hash(value.first))
    h = salvo.std.core.compare.mixHash(h, hash__1(value.second))
    h = salvo.std.core.compare.mixHash(h, hash__2(value.third))
    h = salvo.std.core.compare.mixHash(h, hash__3(value.v3))
    h = salvo.std.core.compare.mixHash(h, hash__4(value.v4))
    return h
}

fun<A, B, C, D, E, F> hash__TupleABCDEF_(value: salvo.Tuple6<A, B, C, D, E, F>, hash: (A) -> Long, hash__1: (B) -> Long, hash__2: (C) -> Long, hash__3: (D) -> Long, hash__4: (E) -> Long, hash__5: (F) -> Long): Long {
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

