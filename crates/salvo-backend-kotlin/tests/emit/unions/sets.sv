// [kt-union-set] A union no declaration names is the sealed interface of its set: one class per
// arm, named by the arm's tag or its type, declared in `salvo.free`. No positional union is emitted.

//--- a_set_is_a_sealed_interface_of_its_arms
//~ emits(free/Free_Str_Int.kt): sealed interface Free_Str_Int {
//~|     val value: Any?
//~|     data class Str(override val value: kotlin.String) : Free_Str_Int
//~|     data class Int(override val value: kotlin.Int) : Free_Str_Int
//~|
//~ !emits: salvo.Union
type Arm(l) = Seen (Str in l) | Count Int

fn first_or_size(s: Str, n: Int) [] -> Arm(s) => s {
    if n > 0 {
        return Count n
    }
    return Seen s
}

fn show(r: Arm(?l)) [Console] -> None {
    when r {
        is Count r_count { println("int ${r_count}") }
        is Seen r_seen { println("str ${r_seen}") }
    }
}

fn main() [use] {
    use StdConsole()
    let word = "word"
    show(first_or_size(word, 3))
    show(first_or_size(word, 0))
}

//--- tagged_arms_of_one_payload_are_two_classes
//~ emits(free/Free_In_Out_90fb700a.kt): data class In(override val value: salvo.main.P) : Free_In_Out_90fb700a
//~ emits(free/Free_In_Out_90fb700a.kt): data class Out(override val value: salvo.main.P) : Free_In_Out_90fb700a
//~ emits: is salvo.free.Free_In_Out_90fb700a.In -> Either.In<P, P>(it.value as P)
type Either<T>(l) = In (T in l) | Out T

struct P { n: Int }

fn first_or<T>(xs: List<T>, d: T) -> Either<T>(xs) => !d {
    let v = get(xs, 0)
    if v is None {
        return Out d
    }
    let Some v_some = v
    return In v_some
}

fn value(e: Either<P>(?l)) -> Int {
    return when e {
        is In e_in { e_in.n }
        is Out e_out { e_out.n * 100 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let ps = List(P { n: 4 })
    let none = List<P>()
    println(value(first_or(ps, P { n: 1 })))
    println(value(first_or(none, P { n: 2 })))
}
