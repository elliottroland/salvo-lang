// [rs-member-name] An actor effect's members named like std trait methods

//--- members_named_like_std_trait_methods
actor effect Bin {
    send fn drop(n: Int)
    send fn clone(n: Int)
    send fn fmt(n: Int)
    send fn eq(n: Int)
    send fn hash(n: Int)
    send fn cmp(n: Int)
    send fn count(out: Reply<Int>) => !out
}

handler Binning() for Ordered Bin {
    mailbox { capacity: 16 }
    state { total: Int = 0 }
    send fn drop(n: Int) { total = total + n }
    send fn clone(n: Int) { total = total + n * 10 }
    send fn fmt(n: Int) { total = total + n * 100 }
    send fn eq(n: Int) { total = total + n * 1000 }
    send fn hash(n: Int) { total = total + n * 10000 }
    send fn cmp(n: Int) { total = total + n * 100000 }
    send fn count(out: Reply<Int>) { out.send(total) }
}

fn main() [use, spawn] {
    use StdConsole()
    let b = spawn Binning() on pool(1)
    use b
    Bin.drop(1)
    Bin.clone(1)
    Bin.fmt(1)
    Bin.eq(1)
    Bin.hash(1)
    Bin.cmp(1)
    let n = waitfor out: Reply<Int> { count(out) }
    println(n)
}
//= stdout
//= 111111

//--- plain_members_named_like_prelude_methods
effect Conv {
    fn into(n: Int) -> Int
    fn to_owned(n: Int) -> Int
    fn clone(n: Int) -> Int
}

handler Plain() for Conv {
    fn into(n: Int) -> Int { return n + 1 }
    fn to_owned(n: Int) -> Int { return n + 2 }
    fn clone(n: Int) -> Int { return n + 3 }
}

handler Counting() for Conv {
    state { calls: Int = 0 }
    fn into(n: Int) -> Int { calls = calls + 1
        return n + calls }
    fn to_owned(n: Int) -> Int { return n + 20 }
    fn clone(n: Int) -> Int { return n + 30 }
}

fn run() [Conv] -> Int {
    return Conv.into(1) + Conv.to_owned(1) + Conv.clone(1)
}

fn main() [use] {
    use StdConsole()
    use Plain()
    println(run())
    use Counting()
    println(run())
}
//= stdout
//= 9
//= 54
