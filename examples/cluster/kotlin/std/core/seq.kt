package salvo.std.core.seq

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, U, E> map__It_Fn_(e_: E, it: It, f: (E, T) -> U, next: (E, It) -> T?): salvo.platform.std.core.list.MutList<U> {
    val out: salvo.platform.std.core.list.MutList<U> = mutableListOf<U>()
    while (true) {
        val __step__2_: T? = next(e_, it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val x: T = __emitted__3_
                salvo.std.core.list.addPlatform_(out, f(e_, x))
            }
            else -> {
                break
            }
        }
    }
    return out
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, E> filter__It_Fn_(e_: E, it: It, keep: (E, T) -> Boolean, next: (E, It) -> T?): salvo.platform.std.core.list.MutList<T> {
    val out: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    while (true) {
        val __step__2_: T? = next(e_, it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val x: T = __emitted__3_
                if (keep(e_, x)) {
                    salvo.std.core.list.addPlatform_(out, x)
                }
            }
            else -> {
                break
            }
        }
    }
    return out
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, A, E> reduce__It_A_Fn_(e_: E, it: It, init: A, f: (E, A, T) -> A, next: (E, It) -> T?): A {
    var acc: A = init
    while (true) {
        val __step__2_: T? = next(e_, it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val x: T = __emitted__3_
                acc = f(e_, acc, x)
            }
            else -> {
                break
            }
        }
    }
    return acc
}

fun<T, U, E> map__List_Fn_(e_: E, list: List<T>, f: (E, T) -> U): salvo.platform.std.core.list.MutList<U> {
    val out: salvo.platform.std.core.list.MutList<U> = mutableListOf<U>()
    for (x in salvo.platform.std.core.list.each(list)) {
        salvo.std.core.list.addPlatform_(out, f(e_, x))
    }
    return out
}

fun<T, E> filter__List_Fn_(e_: E, list: List<T>, keep: (E, T) -> Boolean): salvo.platform.std.core.list.MutList<T> {
    val out: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    for (x in salvo.platform.std.core.list.each(list)) {
        if (keep(e_, x)) {
            salvo.std.core.list.addPlatform_(out, x)
        }
    }
    return out
}

fun<T, A, E> reduce__List_A_Fn_(e_: E, list: List<T>, init: A, f: (E, A, T) -> A): A {
    var acc: A = init
    for (x in salvo.platform.std.core.list.each(list)) {
        acc = f(e_, acc, x)
    }
    return acc
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<D, It, T, U> mapTo(dest: D, it: It, f: (T) -> U, add: (D, U) -> Unit, next: (It) -> T?): D {
    while (true) {
        val __step__2_: T? = next(it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val x: T = __emitted__3_
                add(dest, f(x))
            }
            else -> {
                break
            }
        }
    }
    return dest
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<D, It, T> filterTo(dest: D, it: It, keep: (T) -> Boolean, add: (D, T) -> Unit, copy: (T) -> T, next: (It) -> T?): D {
    while (true) {
        val __step__2_: T? = next(it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val x: T = __emitted__3_
                if (keep(x)) {
                    add(dest, copy(x))
                }
            }
            else -> {
                break
            }
        }
    }
    return dest
}

fun<T> drop(value: T) {
}

data class Mapping<It, T, U, E>(
    var src: It,
    var step: (E, It) -> T?,
    var f: (E, T) -> U,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, U, E> next__Mapping_(e_: E, m: Mapping<It, T, U, E>): U? {
    val step: (E, It) -> T? = m.step
    val x: T? = step(e_, m.src)
    if ((x == null)) {
        return null
    }
    val f: (E, T) -> U = m.f
    val xSome: T = (salvo.unsome((x as Any?)!!) as T)
    val y: U = f(e_, xSome)
    return (salvo.some(y) as U?)
}

fun<It, T, U, E> mapping(it: It, f: (E, T) -> U, next: (E, It) -> T?): Mapping<It, T, U, E> {
    return Mapping<It, T, U, E>(src = it, step = next, f = f)
}

fun<It, T, U, E> detach__Mapping_(it: Mapping<It, T, U, E>): It {
    return it.src
}

data class Filtering<It, T, E>(
    var src: It,
    var step: (E, It) -> T?,
    var keep: (E, T) -> Boolean,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, E> next__Filtering_(e_: E, t: Filtering<It, T, E>): T? {
    val step: (E, It) -> T? = t.step
    val keep: (E, T) -> Boolean = t.keep
    while (true) {
        val x: T? = step(e_, t.src)
        if ((x == null)) {
            return null
        }
        val xSome2: T = (salvo.unsome((x as Any?)!!) as T)
        if (keep(e_, xSome2)) {
            val x__1_: T = (salvo.unsome((x as Any?)!!) as T)
            return (salvo.some(x__1_) as T?)
        }
    }
    throw AssertionError("salvo: unreachable at std.core.seq:378:5")
    return null
}

fun<It, T, E> filtering(it: It, keep: (E, T) -> Boolean, next: (E, It) -> T?): Filtering<It, T, E> {
    return Filtering<It, T, E>(src = it, step = next, keep = keep)
}

fun<It, T, E> detach__Filtering_(it: Filtering<It, T, E>): It {
    return it.src
}

data class Taking<It, T, E>(
    var src: It,
    var step: (E, It) -> T?,
    var left: Int,
)

fun<It, T, E> next__Taking_(e_: E, t: Taking<It, T, E>): T? {
    if ((t.left <= 0)) {
        return null
    }
    t.left = (t.left - 1)
    val step: (E, It) -> T? = t.step
    return step(e_, t.src)
}

fun<It, T, E> taking(it: It, n: Int, next: (E, It) -> T?): Taking<It, T, E> {
    return Taking<It, T, E>(src = it, step = next, left = n)
}

fun<It, T, E> detach__Taking_(it: Taking<It, T, E>): It {
    return it.src
}

data class TakingWhile<It, T, E>(
    var src: It,
    var step: (E, It) -> T?,
    var keep: (E, T) -> Boolean,
    var done: Boolean,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, E> next__TakingWhile_(e_: E, t: TakingWhile<It, T, E>): T? {
    if (t.done) {
        return null
    }
    val step: (E, It) -> T? = t.step
    val x: T? = step(e_, t.src)
    if ((x == null)) {
        t.done = true
        return null
    }
    val keep: (E, T) -> Boolean = t.keep
    val xSome3: T = (salvo.unsome((x as Any?)!!) as T)
    if (keep(e_, xSome3)) {
        val x__1_: T = (salvo.unsome((x as Any?)!!) as T)
        return (salvo.some(x__1_) as T?)
    }
    t.done = true
    return null
}

fun<It, T, E> takingWhile(it: It, keep: (E, T) -> Boolean, next: (E, It) -> T?): TakingWhile<It, T, E> {
    return TakingWhile<It, T, E>(src = it, step = next, keep = keep, done = false)
}

fun<It, T, E> detach__TakingWhile_(it: TakingWhile<It, T, E>): It {
    return it.src
}

data class Skipping<It, T, E>(
    var src: It,
    var step: (E, It) -> T?,
    var left: Int,
)

fun<It, T, E> next__Skipping_(e_: E, t: Skipping<It, T, E>): T? {
    val step: (E, It) -> T? = t.step
    while (true) {
        if (!((t.left > 0))) {
            break
        }
        t.left = (t.left - 1)
        val x: T? = step(e_, t.src)
        if ((x == null)) {
            return null
        }
    }
    return step(e_, t.src)
}

fun<It, T, E> skipping(it: It, n: Int, next: (E, It) -> T?): Skipping<It, T, E> {
    return Skipping<It, T, E>(src = it, step = next, left = n)
}

fun<It, T, E> detach__Skipping_(it: Skipping<It, T, E>): It {
    return it.src
}

data class SkippingWhile<It, T, E>(
    var src: It,
    var step: (E, It) -> T?,
    var skip: (E, T) -> Boolean,
    var started: Boolean,
)

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, E> next__SkippingWhile_(e_: E, t: SkippingWhile<It, T, E>): T? {
    val step: (E, It) -> T? = t.step
    if (t.started) {
        return step(e_, t.src)
    }
    val skip: (E, T) -> Boolean = t.skip
    while (true) {
        val x: T? = step(e_, t.src)
        if ((x == null)) {
            return null
        }
        val xSome4: T = (salvo.unsome((x as Any?)!!) as T)
        if (!(skip(e_, xSome4))) {
            t.started = true
            val x__1_: T = (salvo.unsome((x as Any?)!!) as T)
            return (salvo.some(x__1_) as T?)
        }
    }
    throw AssertionError("salvo: unreachable at std.core.seq:607:5")
    return null
}

fun<It, T, E> skippingWhile(it: It, skip: (E, T) -> Boolean, next: (E, It) -> T?): SkippingWhile<It, T, E> {
    return SkippingWhile<It, T, E>(src = it, step = next, skip = skip, started = false)
}

fun<It, T, E> detach__SkippingWhile_(it: SkippingWhile<It, T, E>): It {
    return it.src
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, E> toList(e_: E, it: It, next: (E, It) -> T?): salvo.platform.std.core.list.MutList<T> {
    val out: salvo.platform.std.core.list.MutList<T> = mutableListOf<T>()
    while (true) {
        val __step__2_: T? = next(e_, it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val x: T = __emitted__3_
                salvo.std.core.list.addPlatform_(out, x)
            }
            else -> {
                break
            }
        }
    }
    return out
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, E> count(e_: E, it: It, next: (E, It) -> T?): Int {
    var n: Int = 0
    while (true) {
        val __step__2_: T? = next(e_, it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val _x: T = __emitted__3_
                n = (n + 1)
            }
            else -> {
                break
            }
        }
    }
    return n
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun<It, T, E> eachMut(e_: E, it: It, f: (E, T) -> Unit, next: (E, It) -> T?) {
    while (true) {
        val __step__2_: T? = next(e_, it)
        when {
            (__step__2_ != null) -> {
                val __emitted__3_: T = (salvo.unsome((__step__2_ as Any?)!!) as T)
                val x: T = __emitted__3_
                f(e_, x)
            }
            else -> {
                break
            }
        }
    }
}

