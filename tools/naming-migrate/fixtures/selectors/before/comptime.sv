export comptime fn cmp<T is Struct>(a: T, b: T) [] -> Int => a, b {
    [for field in T.fields] {
        let c = cmp@[site](a.[field], b.[field])
        let h = mix_hash@compare(c, k@self)
        if c != 0 {
            return c
        }
    }
    return 0
}
