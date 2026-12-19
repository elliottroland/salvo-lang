import shop/list
import shop/list/
import shop/count
import shop/util/

struct Point : Ordered<self> by auto/, Hashed<self> by auto/ {
    x: Int
}

fn run() -> Int {
    return list(1) + inner(1) + weigh(count(1))
}
