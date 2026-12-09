package salvo.std.core.result


sealed interface Result<out T, out E> {
    val value: Any?
    data class Ok<T, E>(override val value: T) : Result<T, E>
    data class Err<T, E>(override val value: E) : Result<T, E>
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> eq(a: Result<T, E>, b: Result<T, E>, eq: (T, T) -> Boolean, eq__1: (E, E) -> Boolean): Boolean {
    return (if (((a is Result.Ok<*, *>) && (b is Result.Ok<*, *>))) {
        val a__1_: T = ((a as Result.Ok<*, *>).value as T)
        val b__2_: T = ((b as Result.Ok<*, *>).value as T)
        eq(a__1_, b__2_)
    } else if (((a is Result.Err<*, *>) && (b is Result.Err<*, *>))) {
        val a__3_: E = ((a as Result.Err<*, *>).value as E)
        val b__4_: E = ((b as Result.Err<*, *>).value as E)
        eq__1(a__3_, b__4_)
    } else {
        false
    })
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> toStr(r: Result<T, E>, toStr: (T) -> String, toStr__1: (E) -> String): String {
    return when {
        (r is Result.Ok<*, *>) -> {
            val r__1_: T = ((r as Result.Ok<*, *>).value as T)
            toStr(r__1_)
        }
        (r is Result.Err<*, *>) -> {
            val r__2_: E = ((r as Result.Err<*, *>).value as E)
            toStr__1(r__2_)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:145:12"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<A, B, E> both(a: Result<A, List<E>>, b: Result<B, List<E>>, copy: (E) -> E): Result<kotlin.Pair<A, B>, List<E>> {
    return when {
        (a is Result.Ok<*, *>) -> {
            val a__1_: A = ((a as Result.Ok<*, *>).value as A)
            when {
                (b is Result.Ok<*, *>) -> {
                    val b__2_: B = ((b as Result.Ok<*, *>).value as B)
                    val x: A = a__1_
                    val y: B = b__2_
                    return Result.Ok<kotlin.Pair<A, B>, List<E>>(kotlin.Pair(x, y))
                }
                (b is Result.Err<*, *>) -> {
                    val b__3_: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return Result.Err<kotlin.Pair<A, B>, List<E>>(b__3_)
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:174:13"))
                }
            }
        }
        (a is Result.Err<*, *>) -> {
            val a__4_: List<E> = ((a as Result.Err<*, *>).value as List<E>)
            when {
                (b is Result.Ok<*, *>) -> {
                    val b__5_: B = ((b as Result.Ok<*, *>).value as B)
                    return Result.Err<kotlin.Pair<A, B>, List<E>>(a__4_)
                }
                (b is Result.Err<*, *>) -> {
                    val b__6_: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return Result.Err<kotlin.Pair<A, B>, List<E>>(salvo.std.core.result.joined(a__4_, b__6_, copy))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:186:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:172:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<A, B, C, E, Fx> map2(fx_: Fx, a: Result<A, List<E>>, b: Result<B, List<E>>, f: (Fx, A, B) -> C, copy: (E) -> E): Result<C, List<E>> {
    return when {
        (a is Result.Ok<*, *>) -> {
            val a__1_: A = ((a as Result.Ok<*, *>).value as A)
            when {
                (b is Result.Ok<*, *>) -> {
                    val b__2_: B = ((b as Result.Ok<*, *>).value as B)
                    val x: A = a__1_
                    val y: B = b__2_
                    return Result.Ok<C, List<E>>(f(fx_, x, y))
                }
                (b is Result.Err<*, *>) -> {
                    val b__3_: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return Result.Err<C, List<E>>(b__3_)
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:217:13"))
                }
            }
        }
        (a is Result.Err<*, *>) -> {
            val a__4_: List<E> = ((a as Result.Err<*, *>).value as List<E>)
            when {
                (b is Result.Ok<*, *>) -> {
                    val b__5_: B = ((b as Result.Ok<*, *>).value as B)
                    return Result.Err<C, List<E>>(a__4_)
                }
                (b is Result.Err<*, *>) -> {
                    val b__6_: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return Result.Err<C, List<E>>(salvo.std.core.result.joined(a__4_, b__6_, copy))
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:229:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std.core.result:215:5"))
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
    return throw AssertionError(("salvo: " + ("two non-empty lists joined are not empty") + " at std.core.result:256:5"))
}

