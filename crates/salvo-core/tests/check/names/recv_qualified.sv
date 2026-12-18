// [name-recv-qual] A qualified function after a receiver is written in
// parentheses, `h.(Net.close)()`: the call `Net.close(h)` with its first
// argument before the dot. A namespace member and an effect member are
// reached by their full name, and a module path inside the parentheses is the
// `x.f@m()` selector. The form shares `.( … )` with the field tuple `p.(a, b)`.

//--- an effect member and a namespace member
effect Net {
    fn close(socket: Int) -> Str
}

namespace Idx {
    fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
        return i + 1
    }
}

namespace List {
    fn pick(xs: List<Int>, i: Int) -> Int? {
        return None
    }
}

fn close_it(socket: Int) [Net] -> Str {
    return socket.(Net.close)()
}

fn pick_it(xs: List<Int>, i: Int) [] -> Int? {
    return xs.(List.pick)(i)
}

fn pick_checked(xs: List<Int>) [] -> Int {
    for i in indices(xs) {
        return xs.(Idx.pick)(i)
    }
    return 0
}

fn alongside(socket: Int) [Net] -> Str {
    return "${socket.(Net.close)()}${Net.close(socket)}"
}

//--- the field tuple is unchanged
struct Pt canbe Mut {
    x: Int
    y: Int
}

fn swap_fields(p: Mut Pt) [] -> Int {
    p.(x, y) = (p.y, p.x)
    return p.x
}

//--- a lowercase name before an argument list is refused
fn double(n: Int) -> Int {
    return n + n
}

fn lowercase(n: Int) -> Int {
    //~ error[path-slash:recv-lowercase]
    return n.(double)()
}

//--- a type or an effect alone names no function
effect Net {
    fn close(socket: Int) -> Str
}

fn no_function(socket: Int) [Net] -> Str {
    //~ error[path-slash:recv-no-function]
    return socket.(Net)()
}

//--- an argument list follows the parentheses
effect Net {
    fn close(socket: Int) -> Str
}

fn no_arguments(socket: Int) [Net] -> Str {
    //~ error[path-slash:recv-no-args]
    return socket.(Net.close)
}

//--- a dotted chain is no call form
effect Net {
    fn close(socket: Int) -> Str
}

fn chain(socket: Int) [Net] -> Str {
    //~ error[struct-field-resolve:not-a-struct]
    return socket.Net.close()
}
