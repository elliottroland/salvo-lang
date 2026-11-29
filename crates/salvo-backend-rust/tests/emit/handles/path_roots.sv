// [proj-root-path] [rs-mut-field] A read-only answer whose root is a field
// path is still a borrow of the whole variable on Rust (roots are erased to
// their variable), so a write to a sibling field while it is in use is
// refused rather than emitted for rustc to reject.

//--- a_read_only_path_answer_live_across_a_sibling_write_is_refused
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { name: Str, members: Mut List<Mut Player> }

fn first(t: Team) -> (Player in t.members)? => t { return get(t.members, 0) }

fn read_then_rename(t: Mut Team) -> Int {
    //~ refused[rs-mut-field:borrow-live]
    let n = first(t) ?: return 0
    t.name = "x"
    return n.hp
}
