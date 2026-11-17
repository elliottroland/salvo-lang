// [platform-value-type] `std.core.seq`'s list fast path: `filter` over a `List`
// answers a view [rs-proj-generic]: a borrow of each element that passes,
// nothing copied (ROADMAP 0.7; a borrow since 0v).

pub fn filter<'a, T>(list: &'a Vec<T>, keep: &mut dyn FnMut(&T) -> bool) -> Vec<&'a T> {
    list.iter().filter(|x| keep(x)).collect()
}

// [proj-type-arg] `filter` over a list of `Mut` elements answers writable
// projections, which are positions on Rust: the indices of the elements that
// pass, resolved against the list at each use.
pub fn filter_positions<T>(list: &Vec<T>, keep: &mut dyn FnMut(&T) -> bool) -> Vec<usize> {
    (0..list.len()).filter(|&i| keep(&list[i])).collect()
}
