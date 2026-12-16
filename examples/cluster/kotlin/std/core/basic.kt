package salvo.std.core.basic


sealed interface Number {
    val value: Any?
    data class Int(override val value: kotlin.Int) : Number
    data class Long(override val value: kotlin.Long) : Number
    data class Double(override val value: kotlin.Double) : Number
    data class Float(override val value: kotlin.Float) : Number
}

fun<A, B> toStr__TupleAB_(value: kotlin.Pair<A, B>, toStr: (A) -> String, toStr__1: (B) -> String): String {
    return "(${toStr(value.first)}, ${toStr__1(value.second)})"
}

fun<A, B, C> toStr__TupleABC_(value: kotlin.Triple<A, B, C>, toStr: (A) -> String, toStr__1: (B) -> String, toStr__2: (C) -> String): String {
    return "(${toStr(value.first)}, ${toStr__1(value.second)}, ${toStr__2(value.third)})"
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

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun toStr__Number_(value: Number): String {
    return (if ((value is Number.Int)) {
        val value__1_: Int = ((value as Number.Int).value as Int)
        (value__1_).toString()
    } else if ((value is Number.Long)) {
        val value__2_: Long = ((value as Number.Long).value as Long)
        (value__2_).toString()
    } else if ((value is Number.Double)) {
        val value__3_: Double = ((value as Number.Double).value as Double)
        (value__3_).toString()
    } else if ((value is Number.Float)) {
        val value__4_: Float = ((value as Number.Float).value as Float)
        (value__4_).toString()
    } else {
        throw AssertionError("salvo: unreachable at std.core.basic:74:16")
    })
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun eq__Number_Number_(a: Number, b: Number): Boolean {
    val eqDiag: Boolean? = (if (((a is Number.Int) && (b is Number.Int))) {
        val a__1_: Int = ((a as Number.Int).value as Int)
        val b__2_: Int = ((b as Number.Int).value as Int)
        ((a__1_) == (b__2_))
    } else if (((a is Number.Long) && (b is Number.Long))) {
        val a__3_: Long = ((a as Number.Long).value as Long)
        val b__4_: Long = ((b as Number.Long).value as Long)
        ((a__3_) == (b__4_))
    } else if (((a is Number.Double) && (b is Number.Double))) {
        val a__5_: Double = ((a as Number.Double).value as Double)
        val b__6_: Double = ((b as Number.Double).value as Double)
        ((a__5_) == (b__6_))
    } else if (((a is Number.Float) && (b is Number.Float))) {
        val a__7_: Float = ((a as Number.Float).value as Float)
        val b__8_: Float = ((b as Number.Float).value as Float)
        ((a__7_) == (b__8_))
    } else {
        null
    })
    if (!((eqDiag == null))) {
        val eqDiag__9_: Boolean = eqDiag!!
        return eqDiag__9_
    }
    return if (((a is Number.Int) && (b is Number.Double))) {
        val a__10_: Int = ((a as Number.Int).value as Int)
        val b__11_: Double = ((b as Number.Double).value as Double)
        return ((a__10_).toDouble() == b__11_)
    } else if (((a is Number.Long) && (b is Number.Double))) {
        val a__12_: Long = ((a as Number.Long).value as Long)
        val b__13_: Double = ((b as Number.Double).value as Double)
        return ((a__12_).toDouble() == b__13_)
    } else if (((a is Number.Int) && (b is Number.Float))) {
        val a__14_: Int = ((a as Number.Int).value as Int)
        val b__15_: Float = ((b as Number.Float).value as Float)
        return ((a__14_).toFloat() == b__15_)
    } else if (((a is Number.Long) && (b is Number.Float))) {
        val a__16_: Long = ((a as Number.Long).value as Long)
        val b__17_: Float = ((b as Number.Float).value as Float)
        return ((a__16_).toFloat() == b__17_)
    } else if (((a is Number.Int) && (b is Number.Long))) {
        val a__18_: Int = ((a as Number.Int).value as Int)
        val b__19_: Long = ((b as Number.Long).value as Long)
        return ((a__18_).toLong() == b__19_)
    } else {
        return salvo.std.core.basic.eq__Number_Number_(b, a)
    }
}

