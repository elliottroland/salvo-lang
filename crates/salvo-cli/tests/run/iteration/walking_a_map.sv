// walking a map [col-map-iter] [col-map-entries] [col-insertion-order]
//
// A `for` over a `Map` or a `SortedMap` yields its entries, each a key and a
// value borrowed from the map; `keys()` walks a copy of the keys and
// `values()` the values. A `Map` walks in insertion order (a key written
// again keeps its place, a removed one leaves a gap the walk skips), a
// `SortedMap` in key order, and both backends print the same.

//--- entries_keys_and_values
struct Item {
    name: Str,
    qty: Int
}

fn main() [use] -> None {
    use StdConsole()
    let stock = Mut Map("pear": 3, "apple": 2, "fig": 5)
    put(stock, "kiwi", 1)
    put(stock, "pear", 4)
    let _gone = remove(stock, "apple")
    for { key, value: n } in stock {
        println("${key}=${n}")
    }
    for e in stock {
        println("entry ${e.key} ${e.value}")
    }
    for name in stock.keys() {
        if name == "fig" {
            let _fig = remove(stock, name)
        }
    }
    let left: Mut List<Str> = Mut List()
    for name in stock.keys() {
        add(left, name)
    }
    println("keys ${to_str(left)}")
    let total = 0
    for n in values(stock) {
        total = total + n
    }
    println("total ${total}")

    let prices = Mut SortedMap("pear": 3, "apple": 2)
    put(prices, "fig", 5)
    put(prices, "banana", 1)
    for { key: fruit, value: price } in prices {
        println("${fruit} costs ${price}")
    }
    for fruit in prices.keys() {
        println(fruit)
    }

    let shelf = Map(1: Item { name: "bolt", qty: 9 }, 0: Item { name: "nut", qty: 4 })
    for { key: slot, value: item } in shelf {
        println("${slot}: ${item.qty} x ${item.name}")
    }
}
//= stdout
//= pear=4
//= fig=5
//= kiwi=1
//= entry pear 4
//= entry fig 5
//= entry kiwi 1
//= keys [pear, kiwi]
//= total 5
//= apple costs 2
//= banana costs 1
//= fig costs 5
//= pear costs 3
//= apple
//= banana
//= fig
//= pear
//= 1: 9 x bolt
//= 0: 4 x nut

//--- the_keys_of_a_map_of_linear_values
// A map of linear values walks its keys as before; its values leave by
// `drain`.
linear struct Ticket {
    id: Int
}

fn redeem(t: Ticket) [Console] -> None => !t {
    println("redeemed ${t.id}")
}

fn main() [use] -> None {
    use StdConsole()
    let m = Mut Map<Str, Ticket>()
    let old = replace(m, "b", Ticket { id: 2 })
    if old is Ticket old_ticket {
        redeem(old_ticket)
    }
    let older = replace(m, "a", Ticket { id: 1 })
    if older is Ticket older_ticket {
        redeem(older_ticket)
    }
    for k in m.keys() {
        println(k)
    }
    drain(m, redeem)
}
//= stdout
//= b
//= a
//= redeemed 2
//= redeemed 1
