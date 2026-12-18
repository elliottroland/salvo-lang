provenance qualifier Good<T> for T

fn Good.new<T canbe linear>(value: T) [] -> +Good T => !value {
    return value
}

type Shape = Circle Int | Square Int

fn main() [use] {
    use StdConsole()
    let xs = List.new(1, 2)
    let ys: Mut List<Int> = List.mut()
    let n = core/list/size(xs)
    let g = Good.new(n)
    let s = Circle(2)
    let t: Shape = Square(3)
    let i = range(3)
    println("${n} ${size(ys)} ${g}")
    for k in i {
        println("${k}")
    }
    let _both = (s, t)
}
