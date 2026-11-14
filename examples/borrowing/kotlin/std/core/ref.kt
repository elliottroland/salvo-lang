package salvo.std.core.ref

import salvo.*

fun<T> NotSame_qualifies_(b: T, a: T): Boolean {
    return !((a === b))
}

