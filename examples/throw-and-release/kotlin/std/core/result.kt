package salvo.std.core.result

fun<T> ok(value: T): T {
    return value
}

fun<T> err(value: T): T {
    return value
}

fun<T> Ok(value: T): T {
    return value
}

fun<T> Err(value: T): T {
    return value
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<E> errs(first: E): List<E> {
    return salvo.std.core.list.List__T_TArray_(first, @Suppress("UNCHECKED_CAST") (arrayOf<Any?>() as Array<E>))
}

fun<T> Errs(value: T): T {
    return value
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<A, B, E> both(a: salvo.Union2<A, List<E>>, b: salvo.Union2<B, List<E>>, copy: (E) -> E): salvo.Union2<kotlin.Pair<A, B>, List<E>> {
    return when {
        (a is salvo.Union2.U1<*, *>) -> {
            val a__1_: A = ((a as salvo.Union2.U1<*, *>).value as A)
            when {
                (b is salvo.Union2.U1<*, *>) -> {
                    val b__2_: B = ((b as salvo.Union2.U1<*, *>).value as B)
                    return salvo.Union2.U1<kotlin.Pair<A, B>, List<E>>(salvo.std.core.result.Ok(kotlin.Pair(a__1_, b__2_)))
                }
                (b is salvo.Union2.U2<*, *>) -> {
                    val b__3_: List<E> = ((b as salvo.Union2.U2<*, *>).value as List<E>)
                    return salvo.Union2.U2<kotlin.Pair<A, B>, List<E>>(salvo.std.core.result.Errs(b__3_))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:197:13"))
                }
            }
        }
        (a is salvo.Union2.U2<*, *>) -> {
            val a__4_: List<E> = ((a as salvo.Union2.U2<*, *>).value as List<E>)
            when {
                (b is salvo.Union2.U1<*, *>) -> {
                    val b__5_: B = ((b as salvo.Union2.U1<*, *>).value as B)
                    return salvo.Union2.U2<kotlin.Pair<A, B>, List<E>>(salvo.std.core.result.Errs(a__4_))
                }
                (b is salvo.Union2.U2<*, *>) -> {
                    val b__6_: List<E> = ((b as salvo.Union2.U2<*, *>).value as List<E>)
                    return salvo.Union2.U2<kotlin.Pair<A, B>, List<E>>(salvo.std.core.result.Errs(salvo.std.core.result.joined(a__4_, b__6_, copy)))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:207:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:195:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<A, B, C, E, Fx> map2(fx_: Fx, a: salvo.Union2<A, List<E>>, b: salvo.Union2<B, List<E>>, f: (Fx, A, B) -> C, copy: (E) -> E): salvo.Union2<C, List<E>> {
    return when {
        (a is salvo.Union2.U1<*, *>) -> {
            val a__1_: A = ((a as salvo.Union2.U1<*, *>).value as A)
            when {
                (b is salvo.Union2.U1<*, *>) -> {
                    val b__2_: B = ((b as salvo.Union2.U1<*, *>).value as B)
                    return salvo.Union2.U1<C, List<E>>(salvo.std.core.result.Ok(f(fx_, a__1_, b__2_)))
                }
                (b is salvo.Union2.U2<*, *>) -> {
                    val b__3_: List<E> = ((b as salvo.Union2.U2<*, *>).value as List<E>)
                    return salvo.Union2.U2<C, List<E>>(salvo.std.core.result.Errs(b__3_))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:238:13"))
                }
            }
        }
        (a is salvo.Union2.U2<*, *>) -> {
            val a__4_: List<E> = ((a as salvo.Union2.U2<*, *>).value as List<E>)
            when {
                (b is salvo.Union2.U1<*, *>) -> {
                    val b__5_: B = ((b as salvo.Union2.U1<*, *>).value as B)
                    return salvo.Union2.U2<C, List<E>>(salvo.std.core.result.Errs(a__4_))
                }
                (b is salvo.Union2.U2<*, *>) -> {
                    val b__6_: List<E> = ((b as salvo.Union2.U2<*, *>).value as List<E>)
                    return salvo.Union2.U2<C, List<E>>(salvo.std.core.result.Errs(salvo.std.core.result.joined(a__4_, b__6_, copy)))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:248:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:236:5"))
        }
    }
}

fun<X> joined(a: List<X>, b: List<X>, copy: (X) -> X): List<X> {
    val errors: salvo.platform.std.core.list.MutList<X> = mutableListOf<X>()
    for (e in salvo.platform.std.core.list.each(a)) {
        salvo.std.core.list.addPlatform_(errors, copy(e))
    }
    for (e in salvo.platform.std.core.list.each(b)) {
        salvo.std.core.list.addPlatform_(errors, copy(e))
    }
    if (salvo.std.core.nonempty.NonEmpty_qualifies_(errors, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        return errors
    }
    return throw AssertionError(("salvo: " + ("two non-empty lists joined are not empty") + " at std.core.result:275:5"))
}

