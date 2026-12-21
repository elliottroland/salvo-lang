package salvo.std.core.result


sealed interface Result<out T, out E> {
    val value: Any?
    data class Ok<T, E>(override val value: T) : Result<T, E>
    data class Err<T, E>(override val value: E) : Result<T, E>, salvo.Traced {
        override var trace: salvo.Trace? = null
        override fun retraced(t: salvo.Trace?): salvo.Traced {
            val copy = Err<T, E>(value)
            copy.trace = t
            return copy
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> eq(a: Result<T, E>, b: Result<T, E>, eq: (T, T) -> Boolean, eq__1: (E, E) -> Boolean): Boolean {
    return (if (((a is Result.Ok<*, *>) && (b is Result.Ok<*, *>))) {
        val aOk3: T = ((a as Result.Ok<*, *>).value as T)
        val bOk3: T = ((b as Result.Ok<*, *>).value as T)
        eq(aOk3, bOk3)
    } else if (((a is Result.Err<*, *>) && (b is Result.Err<*, *>))) {
        val aErr3: E = ((a as Result.Err<*, *>).value as E)
        val bErr5: E = ((b as Result.Err<*, *>).value as E)
        eq__1(aErr3, bErr5)
    } else {
        false
    })
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<T, E> toStr(r: Result<T, E>, toStr: (T) -> String, toStr__1: (E) -> String): String {
    return when {
        (r is Result.Ok<*, *>) -> {
            val rOk: T = ((r as Result.Ok<*, *>).value as T)
            toStr(rOk)
        }
        (r is Result.Err<*, *>) -> {
            val rErr: E = ((r as Result.Err<*, *>).value as E)
            toStr__1(rErr)
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/core/result:151:12"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<A, B, E> both(a: Result<A, List<E>>, b: Result<B, List<E>>, copy: (E) -> E): Result<kotlin.Pair<A, B>, List<E>> {
    return when {
        (a is Result.Ok<*, *>) -> {
            val aOk: A = ((a as Result.Ok<*, *>).value as A)
            when {
                (b is Result.Ok<*, *>) -> {
                    val bOk: B = ((b as Result.Ok<*, *>).value as B)
                    val x: A = aOk
                    val y: B = bOk
                    return salvo.returnedAt<Result<kotlin.Pair<A, B>, List<E>>>(Result.Ok<kotlin.Pair<A, B>, List<E>>(kotlin.Pair(x, y)), "returned\u001Fstd/core/result:188:21\u001Fstd/core/result/both")
                }
                (b is Result.Err<*, *>) -> {
                    val bErr: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return salvo.returnedAt<Result<kotlin.Pair<A, B>, List<E>>>(Result.Err<kotlin.Pair<A, B>, List<E>>(bErr), "returned\u001Fstd/core/result:191:21\u001Fstd/core/result/both")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/core/result:184:13"))
                }
            }
        }
        (a is Result.Err<*, *>) -> {
            val aErr: List<E> = ((a as Result.Err<*, *>).value as List<E>)
            when {
                (b is Result.Ok<*, *>) -> {
                    val b__1_: B = ((b as Result.Ok<*, *>).value as B)
                    return salvo.returnedAt<Result<kotlin.Pair<A, B>, List<E>>>(Result.Err<kotlin.Pair<A, B>, List<E>>(aErr), "returned\u001Fstd/core/result:198:21\u001Fstd/core/result/both")
                }
                (b is Result.Err<*, *>) -> {
                    val bErr2: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return salvo.returnedAt<Result<kotlin.Pair<A, B>, List<E>>>(Result.Err<kotlin.Pair<A, B>, List<E>>(salvo.std.core.result.joined(aErr, bErr2, copy)), "returned\u001Fstd/core/result:201:21\u001Fstd/core/result/both")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/core/result:196:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/core/result:182:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<A, B, C, E, Fx> map2(fx_: Fx, a: Result<A, List<E>>, b: Result<B, List<E>>, f: (Fx, A, B) -> C, copy: (E) -> E): Result<C, List<E>> {
    return when {
        (a is Result.Ok<*, *>) -> {
            val aOk2: A = ((a as Result.Ok<*, *>).value as A)
            when {
                (b is Result.Ok<*, *>) -> {
                    val bOk2: B = ((b as Result.Ok<*, *>).value as B)
                    val x: A = aOk2
                    val y: B = bOk2
                    return salvo.returnedAt<Result<C, List<E>>>(Result.Ok<C, List<E>>(f(fx_, x, y)), "returned\u001Fstd/core/result:231:21\u001Fstd/core/result/map2")
                }
                (b is Result.Err<*, *>) -> {
                    val bErr3: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return salvo.returnedAt<Result<C, List<E>>>(Result.Err<C, List<E>>(bErr3), "returned\u001Fstd/core/result:234:21\u001Fstd/core/result/map2")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/core/result:227:13"))
                }
            }
        }
        (a is Result.Err<*, *>) -> {
            val aErr2: List<E> = ((a as Result.Err<*, *>).value as List<E>)
            when {
                (b is Result.Ok<*, *>) -> {
                    val b__1_: B = ((b as Result.Ok<*, *>).value as B)
                    return salvo.returnedAt<Result<C, List<E>>>(Result.Err<C, List<E>>(aErr2), "returned\u001Fstd/core/result:241:21\u001Fstd/core/result/map2")
                }
                (b is Result.Err<*, *>) -> {
                    val bErr4: List<E> = ((b as Result.Err<*, *>).value as List<E>)
                    return salvo.returnedAt<Result<C, List<E>>>(Result.Err<C, List<E>>(salvo.std.core.result.joined(aErr2, bErr4, copy)), "returned\u001Fstd/core/result:244:21\u001Fstd/core/result/map2")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/core/result:239:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/core/result:225:5"))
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
    return throw AssertionError(("salvo: " + ("two non-empty lists joined are not empty") + " at std/core/result:266:5"))
}

