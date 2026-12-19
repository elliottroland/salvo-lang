provenance qualifier Good<T> for T

constructor fn Good.new<T canbe linear>(value: T) [] -> +Good T => !value {
    return value
}

type Shape = Circle Int | Square Int

fn new(n: Int) [] -> Int {
    return n
}

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2)
    let ys: Mut List<Int> = Mut List()
    let n = core/list/size(xs)
    let g = Good(n)
    let s = Circle(2)
    let t: Shape = Square(3)
    let i = range(3)
    let fresh = new(n)
    println("${n} ${size(ys)} ${g} ${fresh}")
    for k in i {
        println("${k}")
    }
    let _both = (s, t)
}
