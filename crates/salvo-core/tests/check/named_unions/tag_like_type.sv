// [union-decl] A name in a union declaration that is no type declares a tag. A tag whose name is
// close to a type, a qualifier or a claim in scope is warned about: it is likely a misspelling.

//--- a_misspelt_type_is_a_tag
//~ warning[union-decl:tag-like-type]
type A = Strng | Int

//--- a_misspelt_claim_before_a_payload
//~ warning[union-decl:tag-like-type]
type B = Mutt List<Int> | Str

//--- a_user_type_and_a_user_qualifier
struct Account { id: Int }
qualifier Verified for Str

//~ warning[union-decl:tag-like-type]
type C = Acount Int | Str

//~ warning[union-decl:tag-like-type]
type D = Verifed Int | Str

//--- tags_that_are_not_close_are_quiet
type Shape = Circle Int | Square Int
type Wait = Timeout | Refused
type Plural = Ints List<Int> | Strs List<Str>
type Numbered = Other2 Int | Str

//--- a_type_of_the_name_is_no_tag
struct Account { id: Int }
type E = Account | Int

//--- short_tags_and_changed_letters_are_quiet
// A three-letter tag, a tag one changed letter from a name, and a tag whose first letter differs.
struct Last { n: Int }
type Step = Inc Int | Dec Int
type Seen = Lost Int | Str
type Wait = Done | Int

//--- a_swapped_pair_of_letters_warns
//~ warning[union-decl:tag-like-type]
type F = Lsit Int | Str

//--- a_tag_a_name_extends_is_quiet
struct GoodOf { n: Int }
struct Index { n: Int }
type G = Good Int | Inner Str

//--- a_tag_near_an_effect_is_quiet
// An effect is no arm a union could hold, so a tag one letter from one is no misspelling.
effect Probe {
    fn probe() -> Int
}
type H = Probed | Int
