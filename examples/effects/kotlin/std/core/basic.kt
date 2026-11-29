package salvo.std.core.basic

fun<A, B> toStr__TupleAB_(value: kotlin.Pair<A, B>, toStr: (A) -> String, toStr__1: (B) -> String): String {
    return "(${toStr(value.first)}, ${toStr__1(value.second)})"
}

fun<A, B, C> toStr__TupleABC_(value: kotlin.Triple<A, B, C>, toStr: (A) -> String, toStr__1: (B) -> String, toStr__2: (C) -> String): String {
    return "(${toStr(value.first)}, ${toStr__1(value.second)}, ${toStr__2(value.third)})"
}

fun<T> eq__TOpt_TOpt_(a: T?, b: T?, eq: (T, T) -> Boolean): Boolean {
    return (((a == null) && (b == null)) || (if ((!((a == null)) && !((b == null)))) {
        val a__1_: T = a!!
        val b__2_: T = b!!
        eq(a__1_, b__2_)
    } else {
        false
    }))
}

fun<A, B> eq__TupleAB_TupleAB_(a: kotlin.Pair<A, B>, b: kotlin.Pair<A, B>, eq: (A, A) -> Boolean, eq__1: (B, B) -> Boolean): Boolean {
    return (eq(a.first, b.first) && eq__1(a.second, b.second))
}

fun<A, B> cmp__TupleAB_TupleAB_(a: kotlin.Pair<A, B>, b: kotlin.Pair<A, B>, cmp: (A, A) -> Int, cmp__1: (B, B) -> Int): Int {
    val c: Int = cmp(a.first, b.first)
    if ((c != 0)) {
        return c
    }
    return cmp__1(a.second, b.second)
}

fun<A, B, C> eq__TupleABC_TupleABC_(a: kotlin.Triple<A, B, C>, b: kotlin.Triple<A, B, C>, eq: (A, A) -> Boolean, eq__1: (B, B) -> Boolean, eq__2: (C, C) -> Boolean): Boolean {
    return ((eq(a.first, b.first) && eq__1(a.second, b.second)) && eq__2(a.third, b.third))
}

fun<A, B, C> cmp__TupleABC_TupleABC_(a: kotlin.Triple<A, B, C>, b: kotlin.Triple<A, B, C>, cmp: (A, A) -> Int, cmp__1: (B, B) -> Int, cmp__2: (C, C) -> Int): Int {
    val c: Int = cmp(a.first, b.first)
    if ((c != 0)) {
        return c
    }
    val d: Int = cmp__1(a.second, b.second)
    if ((d != 0)) {
        return d
    }
    return cmp__2(a.third, b.third)
}

fun<A, B, C, D> eq__TupleABCD_TupleABCD_(a: salvo.Tuple4<A, B, C, D>, b: salvo.Tuple4<A, B, C, D>, eq: (A, A) -> Boolean, eq__1: (B, B) -> Boolean, eq__2: (C, C) -> Boolean, eq__3: (D, D) -> Boolean): Boolean {
    return (((eq(a.first, b.first) && eq__1(a.second, b.second)) && eq__2(a.third, b.third)) && eq__3(a.v3, b.v3))
}

fun<A, B, C, D> cmp__TupleABCD_TupleABCD_(a: salvo.Tuple4<A, B, C, D>, b: salvo.Tuple4<A, B, C, D>, cmp: (A, A) -> Int, cmp__1: (B, B) -> Int, cmp__2: (C, C) -> Int, cmp__3: (D, D) -> Int): Int {
    val c0: Int = cmp(a.first, b.first)
    if ((c0 != 0)) {
        return c0
    }
    val c1: Int = cmp__1(a.second, b.second)
    if ((c1 != 0)) {
        return c1
    }
    val c2: Int = cmp__2(a.third, b.third)
    if ((c2 != 0)) {
        return c2
    }
    return cmp__3(a.v3, b.v3)
}

fun<A, B, C, D, E> eq__TupleABCDE_TupleABCDE_(a: salvo.Tuple5<A, B, C, D, E>, b: salvo.Tuple5<A, B, C, D, E>, eq: (A, A) -> Boolean, eq__1: (B, B) -> Boolean, eq__2: (C, C) -> Boolean, eq__3: (D, D) -> Boolean, eq__4: (E, E) -> Boolean): Boolean {
    return ((((eq(a.first, b.first) && eq__1(a.second, b.second)) && eq__2(a.third, b.third)) && eq__3(a.v3, b.v3)) && eq__4(a.v4, b.v4))
}

fun<A, B, C, D, E> cmp__TupleABCDE_TupleABCDE_(a: salvo.Tuple5<A, B, C, D, E>, b: salvo.Tuple5<A, B, C, D, E>, cmp: (A, A) -> Int, cmp__1: (B, B) -> Int, cmp__2: (C, C) -> Int, cmp__3: (D, D) -> Int, cmp__4: (E, E) -> Int): Int {
    val c0: Int = cmp(a.first, b.first)
    if ((c0 != 0)) {
        return c0
    }
    val c1: Int = cmp__1(a.second, b.second)
    if ((c1 != 0)) {
        return c1
    }
    val c2: Int = cmp__2(a.third, b.third)
    if ((c2 != 0)) {
        return c2
    }
    val c3: Int = cmp__3(a.v3, b.v3)
    if ((c3 != 0)) {
        return c3
    }
    return cmp__4(a.v4, b.v4)
}

fun<A, B, C, D, E, F> eq__TupleABCDEF_TupleABCDEF_(a: salvo.Tuple6<A, B, C, D, E, F>, b: salvo.Tuple6<A, B, C, D, E, F>, eq: (A, A) -> Boolean, eq__1: (B, B) -> Boolean, eq__2: (C, C) -> Boolean, eq__3: (D, D) -> Boolean, eq__4: (E, E) -> Boolean, eq__5: (F, F) -> Boolean): Boolean {
    return (((((eq(a.first, b.first) && eq__1(a.second, b.second)) && eq__2(a.third, b.third)) && eq__3(a.v3, b.v3)) && eq__4(a.v4, b.v4)) && eq__5(a.v5, b.v5))
}

fun<A, B, C, D, E, F> cmp__TupleABCDEF_TupleABCDEF_(a: salvo.Tuple6<A, B, C, D, E, F>, b: salvo.Tuple6<A, B, C, D, E, F>, cmp: (A, A) -> Int, cmp__1: (B, B) -> Int, cmp__2: (C, C) -> Int, cmp__3: (D, D) -> Int, cmp__4: (E, E) -> Int, cmp__5: (F, F) -> Int): Int {
    val c0: Int = cmp(a.first, b.first)
    if ((c0 != 0)) {
        return c0
    }
    val c1: Int = cmp__1(a.second, b.second)
    if ((c1 != 0)) {
        return c1
    }
    val c2: Int = cmp__2(a.third, b.third)
    if ((c2 != 0)) {
        return c2
    }
    val c3: Int = cmp__3(a.v3, b.v3)
    if ((c3 != 0)) {
        return c3
    }
    val c4: Int = cmp__4(a.v4, b.v4)
    if ((c4 != 0)) {
        return c4
    }
    return cmp__5(a.v5, b.v5)
}

