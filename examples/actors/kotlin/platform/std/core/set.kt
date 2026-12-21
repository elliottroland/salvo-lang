// [platform-value-type] [platform-slots] std's set, for `std.core.set`'s `platform
// type Set<T>(?hash, ?eq) canbe Mut`: one insertion-ordered slab for every
// identity (ROADMAP §0j step 7, user decision 2026-10-06). The identity is
// the type's, not the value's: every operation is handed the `hash` and `eq`
// its call resolved, lent for the call [platform-fn-value], and the set keeps
// nothing but the elements and the digest each was filed under.
//
// The operations are `inline`, so a call that passes the canonical `hash`/
// `eq` as lambdas (what the generated wrappers do) compiles to the direct
// `hashCode`/`==` with nothing boxed — the fast path, with no second code
// path to keep in step [kt-keyed].
package salvo.platform.std.core.set

typealias Set<T> = SalvoSet<T>
typealias MutSet<T> = SalvoSet<T>

/**
 * Elements in first-insertion order ([SalvoSet.TOMB] where one was removed),
 * the digest each was filed under, and an open-addressing index over a
 * power-of-two table holding `slot + 1` (0 is empty). A removed element's
 * index entry stays until the next rebuild, which compacts the slots too.
 */
class SalvoSet<T> @PublishedApi internal constructor() : Iterable<T> {
    @PublishedApi internal var elems: Array<Any?> = arrayOfNulls(8)
    @PublishedApi internal var digests: LongArray = LongArray(8)
    @PublishedApi internal var count = 0
    @PublishedApi internal var live = 0
    @PublishedApi internal var index: IntArray = IntArray(16)

    @PublishedApi internal fun home(digest: Long): Int {
        val h = digest xor (digest ushr 29) xor (digest ushr 47)
        return h.toInt() and (index.size - 1)
    }

    /** The slot holding an element equal to [elem], or -1. */
    @Suppress("UNCHECKED_CAST")
    @PublishedApi internal inline fun find(elem: T, digest: Long, eq: (T, T) -> Boolean): Int {
        val mask = index.size - 1
        var i = home(digest)
        while (true) {
            val at = index[i]
            if (at == 0) return -1
            val s = at - 1
            if (digests[s] == digest) {
                val e = elems[s]
                if (e !== TOMB && eq(e as T, elem)) return s
            }
            i = (i + 1) and mask
        }
    }

    @PublishedApi internal fun append(elem: T, digest: Long) {
        if ((count + 1) * 4 > index.size * 3) rebuild()
        if (count == elems.size) {
            elems = elems.copyOf(count * 2)
            digests = digests.copyOf(count * 2)
        }
        elems[count] = elem
        digests[count] = digest
        count++
        live++
        place(count - 1)
    }

    private fun place(s: Int) {
        val mask = index.size - 1
        var i = home(digests[s])
        while (index[i] != 0) i = (i + 1) and mask
        index[i] = s + 1
    }

    /** Compacts the slots and re-files every element in a table sized for them. */
    private fun rebuild() {
        var w = 0
        for (r in 0 until count) {
            if (elems[r] !== TOMB) {
                elems[w] = elems[r]
                digests[w] = digests[r]
                w++
            }
        }
        for (r in w until count) elems[r] = null
        count = w
        var cap = 16
        while (cap * 3 < (count + 1) * 8) cap *= 2
        index = IntArray(cap)
        for (s in 0 until count) place(s)
    }

    @PublishedApi internal fun removeAt(s: Int) {
        elems[s] = TOMB
        live--
        if (count > 2 * live + 8) rebuild()
    }

    @Suppress("UNCHECKED_CAST")
    override fun iterator(): Iterator<T> = object : Iterator<T> {
        private var at = skip(0)

        private fun skip(from: Int): Int {
            var i = from
            while (i < count && elems[i] === TOMB) i++
            return i
        }

        override fun hasNext(): Boolean = at < count

        override fun next(): T {
            val e = elems[at] as T
            at = skip(at + 1)
            return e
        }
    }

    /** A fresh set with the same elements, filed the same way. */
    fun copy(): SalvoSet<T> {
        val out = SalvoSet<T>()
        @Suppress("UNCHECKED_CAST")
        for (s in 0 until count) if (elems[s] !== TOMB) out.append(elems[s] as T, digests[s])
        return out
    }

    /**
     * Order-blind, as a set is: the same elements, each found under the digest
     * the other set filed it by. Host equality on the elements — what a data
     * class holding a set compares by (ROADMAP §0j step 8 owns replacing it).
     */
    @Suppress("UNCHECKED_CAST")
    override fun equals(other: Any?): Boolean {
        if (other !is SalvoSet<*>) return false
        if (live != other.live) return false
        val o = other as SalvoSet<Any?>
        for (s in 0 until count) {
            val e = elems[s]
            if (e === TOMB) continue
            if (o.find(e, digests[s]) { a, b -> a == b } < 0) return false
        }
        return true
    }

    override fun hashCode(): Int {
        var h = 0L
        for (s in 0 until count) if (elems[s] !== TOMB) h += digests[s]
        return (h xor (h ushr 32)).toInt()
    }

    override fun toString(): String = joinToString(", ", "{", "}")

    @PublishedApi internal companion object {
        @PublishedApi internal val TOMB = Any()
    }
}

/**
 * [platform-value-type] For host code: a set kept **canonically** — the
 * identity Salvo resolves for an intrinsic element type, whose `hash` is the
 * JVM's `hashCode` and whose `eq` is `==`. A repeated element: the last wins.
 */
fun <T> canonicalSet(elems: Iterable<T>): SalvoSet<T> {
    val s = SalvoSet<T>()
    for (e in elems) put(s, e, { it.hashCode().toLong() }, { a, b -> a == b })
    return s
}

/** Adds [elem], or overwrites an equal one in place: the last wins [col-duplicate-keys]. */
@PublishedApi internal inline fun <T> put(s: SalvoSet<T>, elem: T, hash: (T) -> Long, eq: (T, T) -> Boolean) {
    val d = hash(elem)
    val i = s.find(elem, d, eq)
    if (i >= 0) s.elems[i] = elem else s.append(elem, d)
}

// [platform-iterable] The host's loop over a set: its elements, in insertion order.
fun <T> each(set: Set<T>): Iterable<T> = set

inline fun <T> Set_new(elems: List<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): Set<T> = Set_Mut_new(elems, hash, eq)

inline fun <T> Set_Mut_new(elems: List<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): MutSet<T> {
    val s = SalvoSet<T>()
    for (e in elems) put(s, e, hash, eq)
    return s
}

inline fun <T> setBy(size: Int, init: (Int) -> T, hash: (T) -> Long, eq: (T, T) -> Boolean): Set<T> =
    mutSetBy(size, init, hash, eq)

inline fun <T> mutSetBy(size: Int, init: (Int) -> T, hash: (T) -> Long, eq: (T, T) -> Boolean): MutSet<T> {
    val s = SalvoSet<T>()
    for (i in 0 until size) put(s, init(i), hash, eq)
    return s
}

inline fun <T> toSet(list: List<T>, hash: (T) -> Long, eq: (T, T) -> Boolean): Set<T> {
    val s = SalvoSet<T>()
    for (e in list) put(s, e, hash, eq)
    return s
}

inline fun <T> add(set: MutSet<T>, elem: T, hash: (T) -> Long, eq: (T, T) -> Boolean): Boolean {
    val d = hash(elem)
    if (set.find(elem, d, eq) >= 0) return false
    set.append(elem, d)
    return true
}

inline fun <T> remove(set: MutSet<T>, elem: T, hash: (T) -> Long, eq: (T, T) -> Boolean): Boolean {
    val i = set.find(elem, hash(elem), eq)
    if (i < 0) return false
    set.removeAt(i)
    return true
}

inline fun <T> contains(set: Set<T>, elem: T, hash: (T) -> Long, eq: (T, T) -> Boolean): Boolean =
    set.find(elem, hash(elem), eq) >= 0

fun <T> size(set: Set<T>): Int = set.live

// In insertion order [col-insertion-order].
fun <T> toList(set: Set<T>): MutableList<T> = set.toMutableList()
