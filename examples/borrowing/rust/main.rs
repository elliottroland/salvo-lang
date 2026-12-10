#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "unions/mod.rs"]
pub mod unions;
#[path = "lent.rs"]
pub mod lent;
#[path = "strings.rs"]
pub mod strings;
#[path = "seq.rs"]
pub mod seq;
#[path = "index.rs"]
pub mod index;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/checked.rs"]
pub mod std_core_checked;
#[path = "std/core/compare.rs"]
pub mod std_core_compare;
#[path = "std/core/console.rs"]
pub mod std_core_console;
#[path = "std/core/index.rs"]
pub mod std_core_index;
#[path = "std/core/iterator.rs"]
pub mod std_core_iterator;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/ref.rs"]
pub mod std_core_ref;
#[path = "std/core/seq.rs"]
pub mod std_core_seq;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_ref::Disjoint_qualifies_;
use crate::std_core_iterator::Finished;
use crate::std_core_index::Idx__Int_qualifies_;
use crate::std_core_list::ListIter;
use crate::std_core_list::List__T_TArray_;
use crate::std_core_list::Mut_List;
use crate::std_core_list::add_platform_;
use crate::std_core_seq::filter__It_Fn_;
use crate::std_core_list::get;
use crate::std_core_list::get_platform_;
use crate::std_core_list::iter;
use crate::std_core_list::next__ListIter_;
use crate::std_core_console::println__Str_;
use crate::std_core_list::size_platform_;
use crate::std_core_list::to_str;
use crate::std_core_list::update;


#[derive(Clone, Debug, PartialEq)]
pub struct Fighter {
    pub name: String,
    pub hp: i32,
    pub energy: i32,
}
crate::lent::lent_by_clone!([] Fighter);

impl crate::wire::__Wire_ for Fighter {
    fn __name_() -> String {
        "Fighter§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
        crate::wire::__Wire_::__enc_(&self.hp, out);
        crate::wire::__Wire_::__enc_(&self.energy, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
            hp: crate::wire::__Wire_::__dec_(r)?,
            energy: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn named<'a_>(roster: &'a_ Vec<crate::Fighter>, name: &str) -> Option<&'a_ crate::Fighter> {
    for mut f in roster.iter() {
        if (&f.name[..] == &name[..]) {
            return Some(f);
        };
    }
    return None;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Window<'s_> {
    pub roster: &'s_ Vec<crate::Fighter>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_] Window<'s_>);

pub fn window(roster: &Vec<crate::Fighter>) -> crate::Window<'_> {
    return crate::Window { roster: roster, at: 0i32 };
}

pub fn peek<'a_>(w: &crate::Window<'a_>) -> Option<&'a_ crate::Fighter> {
    return { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(w.roster, w.at) { Some(__l1__) => Some(&w.roster[__l1__]), None => None } };
}

pub fn heal(f: &mut crate::Fighter) {
    f.hp = i32::wrapping_add(f.hp, 10i32);
    return;
}

pub fn wounded(squad: &Vec<crate::Fighter>) -> Option<usize> {
    for __li1__ in 0..squad.len() {
        let f = &squad[__li1__];
        if (f.hp < 10i32) {
            return Some(__li1__);
        };
    }
    return None;
}

pub fn rally_at<L: crate::lent::Own>(squad: &mut Vec<crate::Fighter>, l: &L, get: &mut dyn FnMut(&Vec<crate::Fighter>, &L) -> Option<usize>) {
    crate::heal({
        let __h1__: Option<usize> = get(&*squad, l);
        if __h1__.map(|__x_| &squad[__x_]).is_some() {
            let __h2__ = __h1__.expect("salvo: value is absent");
            &mut squad[__h2__]
        } else {
            panic!("salvo: unreachable at main:103:27")
        }
    });
    return;
}

pub fn duel(a: &mut crate::Fighter, d: &mut crate::Fighter) {
    a.hp = i32::wrapping_sub(a.hp, 1i32);
    d.hp = i32::wrapping_sub(d.hp, 2i32);
    return;
}

pub fn strike(c: &mut Vec<crate::Fighter>, __c1_: usize, __c2_: usize) {
    c[__c1_].energy = i32::wrapping_sub(c[__c1_].energy, 1i32);
    c[__c2_].hp = i32::wrapping_sub(c[__c2_].hp, 2i32);
    return;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Squad {
    pub banner: String,
    pub members: Vec<crate::Fighter>,
}
crate::lent::lent_by_clone!([] Squad);

impl crate::wire::__Wire_ for Squad {
    fn __name_() -> String {
        "Squad§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.banner, out);
        crate::wire::__Wire_::__enc_(&self.members, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            banner: crate::wire::__Wire_::__dec_(r)?,
            members: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn rotate(members: &mut Vec<crate::Fighter>, __c1_: usize, __c2_: usize) {
    members[__c1_].energy = i32::wrapping_sub(members[__c1_].energy, 1i32);
    members[__c2_].energy = i32::wrapping_add(members[__c2_].energy, 1i32);
    return;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Camp {
    pub supplies: i32,
    pub banners: Vec<String>,
}
crate::lent::lent_by_clone!([] Camp);

impl crate::wire::__Wire_ for Camp {
    fn __name_() -> String {
        "Camp§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.supplies, out);
        crate::wire::__Wire_::__enc_(&self.banners, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            supplies: crate::wire::__Wire_::__dec_(r)?,
            banners: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn spend(camp: &mut crate::Camp, mut n: i32) {
    camp.supplies = i32::wrapping_sub(camp.supplies, n);
    return;
}

pub fn hoist(camp: &mut crate::Camp, mut banner: String) {
    crate::std_core_list::add_platform_::<String>(&mut camp.banners, banner);
    return;
}

pub fn main() {
    let mut __tmp1__;
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut roster: Vec<crate::Fighter> = crate::std_core_list::List__T_TArray_::<crate::Fighter>(crate::Fighter { name: String::from("Ada"), hp: 30i32, energy: 4i32 }, crate::lent::SalvoArray(vec![crate::Fighter { name: String::from("Bo"), hp: 8i32, energy: 9i32 }]));
    let mut ada: &crate::Fighter = {
        __tmp1__ = String::from("Ada");
        let mut __pick2_: Option<&crate::Fighter> = crate::named(&roster, &__tmp1__);
        if __pick2_.is_some() {
            let mut __pick2__3_ = __pick2_.unwrap();
            __pick2__3_
        } else {
            panic!("salvo: unreachable at main:192:39")
        }
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. found {}, hp {}", ada.name, ada.hp));
    let mut names: Vec<String> = vec![];
    crate::std_core_list::add_platform_::<String>(&mut names, (ada.name).to_string());
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. copied out {}", crate::std_core_list::to_str::<String>(&names, &mut |__a0_: &str| format!("{}", __a0_))));
    let mut w: crate::Window<'_> = crate::window(&roster);
    w.at = 1i32;
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. window at {}: {}", w.at, {
        let mut __proj__5_: &crate::Fighter = {
            let mut __pick3_: Option<&crate::Fighter> = crate::peek(&w);
            if __pick3_.is_some() {
                let mut __pick3__4_ = __pick3_.unwrap();
                __pick3__4_
            } else {
                panic!("salvo: unreachable at main:206:50")
            }
        };
        __proj__5_.name.clone()
    }));
    let mut pass: crate::std_core_list::ListIter<'_, crate::Fighter> = crate::std_core_list::iter::<crate::Fighter>(&roster);
    let mut __tmp2__ = ();
    let mut standing: Vec<&crate::Fighter> = crate::std_core_seq::filter__It_Fn_::<crate::std_core_list::ListIter<'_, crate::Fighter>, &crate::Fighter, ()>(&__tmp2__, &mut pass, &mut |mut __leff0_, mut f| -> bool {
        return (f.hp > 10i32);
    }, &mut |mut __fx0_, mut __a0_| -> crate::unions::Union2<&crate::Fighter, crate::std_core_iterator::Finished> {
        crate::std_core_list::next__ListIter_(&mut *__a0_)
    });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. {} of {} still standing", crate::std_core_list::size_platform_(&standing), crate::std_core_list::size_platform_::<crate::Fighter>(&roster)));
    let mut bench: Vec<crate::Fighter> = crate::std_core_list::Mut_List::<crate::Fighter>(crate::Fighter { name: String::from("Cy"), hp: 12i32, energy: 2i32 }, crate::lent::SalvoArray(vec![]));
    crate::std_core_list::add_platform_::<crate::Fighter>(&mut bench, crate::Fighter { name: String::from("Dee"), hp: 6i32, energy: 7i32 });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. bench {}, front {} (a reading, not a handle)", crate::std_core_list::size_platform_::<crate::Fighter>(&bench), {
        let mut __proj__7_: &crate::Fighter = {
            let mut __pick4_: Option<&crate::Fighter> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&bench, 0i32) { Some(__l3__) => Some(&bench[__l3__]), None => None } };
            if __pick4_.is_some() {
                let mut __pick4__6_ = __pick4_.unwrap();
                __pick4__6_
            } else {
                panic!("salvo: unreachable at main:223:65")
            }
        };
        __proj__7_.name.clone()
    }));
    let mut squad: Vec<crate::Fighter> = crate::std_core_list::List__T_TArray_::<crate::Fighter>(crate::Fighter { name: String::from("Ada"), hp: 30i32, energy: 4i32 }, crate::lent::SalvoArray(vec![crate::Fighter { name: String::from("Bo"), hp: 8i32, energy: 9i32 }]));
    let __h4__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, 0i32).expect("salvo: value is absent at main:235:33");
    squad[__h4__].hp = i32::wrapping_add(squad[__h4__].hp, 1i32);
    let mut n: i32 = crate::std_core_list::size_platform_::<crate::Fighter>(&squad);
    squad[__h4__].hp = i32::wrapping_add(squad[__h4__].hp, n);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. {} at {} after a read in the middle", {
        let __h5__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, 0i32).expect("salvo: value is absent at main:239:37");
        squad[__h5__].name.clone()
    }, {
        let __h6__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, 0i32).expect("salvo: value is absent at main:239:82");
        squad[__h6__].hp
    }));
    crate::heal({
        let __h7__: Option<usize> = crate::wounded(&squad);
        if __h7__.map(|__x_| &squad[__x_]).is_some() {
            let __h8__ = __h7__.expect("salvo: value is absent");
            &mut squad[__h8__]
        } else {
            panic!("salvo: unreachable at main:242:28")
        }
    });
    crate::rally_at::<i32>(&mut squad, &1i32, &mut |__a0_: &Vec<crate::Fighter>, __a1_: &i32| crate::std_core_list::get_platform_::<_, crate::seq::Owned>(__a0_, *__a1_));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. after the searches: {} {}", {
        let __h9__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, 0i32).expect("salvo: value is absent at main:247:57");
        squad[__h9__].hp
    }, {
        let __h10__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, 1i32).expect("salvo: value is absent at main:247:97");
        squad[__h10__].hp
    }));
    let mut i: i32 = 0i32;
    let mut j: i32 = 1i32;
    let __h11__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, i).expect("salvo: value is absent at main:263:30");
    let __h12__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, j).expect("salvo: value is absent at main:264:30");
    if crate::std_core_ref::Disjoint_qualifies_::<crate::Fighter>(&squad[__h12__], &squad[__h11__], &mut |__a0_: &crate::Fighter, __a1_: &crate::Fighter| !std::ptr::eq(__a0_, __a1_)) {
        squad[__h11__].hp = i32::wrapping_add(squad[__h11__].hp, 1i32);
        squad[__h12__].hp = i32::wrapping_add(squad[__h12__].hp, 1i32);
        { let (__pm15__, __pm16__) = if __h11__ != __h12__ { let (__u13__, __w14__) = crate::seq::salvo_pair_mut(&mut squad[..], __h11__, __h12__).expect("salvo: value is absent"); (&mut (*__u13__), &mut (*__w14__)) } else { panic!("salvo: two handles to one element at main:268:9") }; crate::duel(__pm15__, __pm16__) };
        squad[__h11__].energy = i32::wrapping_add(squad[__h11__].energy, 100i32);
        squad[__h12__].energy = i32::wrapping_add(squad[__h12__].energy, 200i32);
    };
    if crate::std_core_index::Idx__Int_qualifies_::<Vec<crate::Fighter>>(i, &squad, &mut |__a0_: &Vec<crate::Fighter>| crate::std_core_list::size_platform_(__a0_)) {
        if crate::std_core_index::Idx__Int_qualifies_::<Vec<crate::Fighter>>(j, &squad, &mut |__a0_: &Vec<crate::Fighter>| crate::std_core_list::size_platform_(__a0_)) {
            crate::std_core_list::update::<crate::Fighter, ()>(&(), &mut squad, i, &mut |mut __leff0_, mut f| {
                f.energy = i32::wrapping_add(f.energy, 1i32);
            });
            crate::std_core_console::println__Str_(&__handle__2_, &format!("3. {} {} (total reads: `Idx` survived)", {
                let __h17__: usize = crate::std_core_list::get::<_, crate::seq::Owned>(&squad, i);
                squad[__h17__].energy
            }, {
                let __h18__: usize = crate::std_core_list::get::<_, crate::seq::Owned>(&squad, j);
                squad[__h18__].energy
            }));
        };
    };
    { let __q19__ = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, i).expect("salvo: value is absent at main:288:36"); let __c20__ = __q19__; let __q21__ = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, j).expect("salvo: value is absent at main:288:69"); let __c22__ = __q21__; crate::strike(&mut squad, __c20__, __c22__) };
    { let __q23__ = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, i).expect("salvo: value is absent at main:291:36"); let __c24__ = __q23__; let __q25__ = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, i).expect("salvo: value is absent at main:291:69"); let __c26__ = __q25__; crate::strike(&mut squad, __c24__, __c26__) };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. {} hp / {} energy after striking itself", {
        let __h27__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, 0i32).expect("salvo: value is absent at main:292:37");
        squad[__h27__].hp
    }, {
        let __h28__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&squad, 0i32).expect("salvo: value is absent at main:292:82");
        squad[__h28__].energy
    }));
    let mut team: crate::Squad = crate::Squad { banner: String::from("Red"), members: crate::std_core_list::List__T_TArray_::<crate::Fighter>(crate::Fighter { name: String::from("Cy"), hp: 12i32, energy: 2i32 }, crate::lent::SalvoArray(vec![crate::Fighter { name: String::from("Dee"), hp: 6i32, energy: 7i32 }])) };
    { let __q29__ = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&team.members, i).expect("salvo: value is absent at main:300:50"); let __c30__ = __q29__; let __q31__ = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&team.members, j).expect("salvo: value is absent at main:300:90"); let __c32__ = __q31__; crate::rotate(&mut team.members, __c30__, __c32__) };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. {}: {} {}", team.banner, {
        let __h33__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&team.members, 0i32).expect("salvo: value is absent at main:301:60");
        team.members[__h33__].energy
    }, {
        let __h34__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&team.members, 1i32).expect("salvo: value is absent at main:301:111");
        team.members[__h34__].energy
    }));
    let mut camp: crate::Camp = crate::Camp { supplies: 10i32, banners: crate::std_core_list::Mut_List::<String>(String::from("red"), crate::lent::SalvoArray(vec![])) };
    crate::spend(&mut camp, 3i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. supplies {}, banners {}", camp.supplies, crate::std_core_list::to_str::<String>(&camp.banners, &mut |__a0_: &str| format!("{}", __a0_))));
    crate::hoist(&mut camp, String::from("blue"));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. banners {}", crate::std_core_list::to_str::<String>(&camp.banners, &mut |__a0_: &str| format!("{}", __a0_))));
}
