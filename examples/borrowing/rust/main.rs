#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "unions/mod.rs"]
pub mod unions;
#[path = "seq.rs"]
pub mod seq;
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
#[path = "platform/std/core/seq.rs"]
pub mod platform_std_core_seq;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_ref::Disjoint_qualifies_;
use crate::std_core_iterator::Finished;
use crate::std_core_index::Idx__Int_qualifies_;
use crate::std_core_list::ListIter;
use crate::std_core_list::List__T_TArray_;
use crate::std_core_list::Mut_List;
use crate::std_core_list::add_platform_;
use crate::std_core_list::at_platform_;
use crate::std_core_ref::disjoint;
use crate::std_core_seq::filter;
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

impl crate::wire::__Wire_ for Fighter {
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

pub fn named<'a_>(roster: &'a_ Vec<crate::Fighter>, name: &String) -> Option<&'a_ crate::Fighter> {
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

pub fn window(roster: &Vec<crate::Fighter>) -> crate::Window<'_> {
    return crate::Window { roster: roster, at: 0i32 };
}

pub fn peek<'a_>(w: &crate::Window<'a_>) -> Option<&'a_ crate::Fighter> {
    return crate::std_core_list::get_platform_::<crate::Fighter>(w.roster, w.at);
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

pub fn rally_at<L: Clone>(squad: &mut Vec<crate::Fighter>, l: &L, at: &mut dyn FnMut(&Vec<crate::Fighter>, &L) -> Option<usize>) {
    crate::heal({
        let __h1__: Option<usize> = at(&*squad, l);
        if __h1__.map(|__x_| &squad[__x_]).is_some() {
            let __h2__ = __h1__.expect("salvo: value is absent");
            &mut squad[__h2__]
        } else {
            panic!("salvo: unreachable at main:102:26")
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

impl crate::wire::__Wire_ for Squad {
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

impl crate::wire::__Wire_ for Camp {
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
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut roster: Vec<crate::Fighter> = crate::std_core_list::List__T_TArray_::<crate::Fighter>(crate::Fighter { name: String::from("Ada"), hp: 30i32, energy: 4i32 }, vec![crate::Fighter { name: String::from("Bo"), hp: 8i32, energy: 9i32 }]);
    let mut ada: &crate::Fighter = {
        let mut __tmp1__ = String::from("Ada");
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
    crate::std_core_list::add_platform_::<String>(&mut names, (ada.name).clone());
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. copied out {}", crate::std_core_list::to_str::<String>(&names, &mut |__a0_: &String| format!("{}", __a0_))));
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
    let mut standing: Vec<&crate::Fighter> = crate::std_core_seq::filter::<crate::std_core_list::ListIter<'_, crate::Fighter>, &crate::Fighter, ()>(&__tmp2__, &mut pass, &mut |mut __leff0_, mut f| -> bool {
        let f = *f;
        return (f.hp > 10i32);
    }, &mut |mut __fx0_, mut __a0_| -> crate::unions::Union2<&crate::Fighter, crate::std_core_iterator::Finished> {
        crate::std_core_list::next__ListIter_(&mut *__a0_)
    });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. {} of {} still standing", crate::std_core_list::size_platform_(&standing), crate::std_core_list::size_platform_::<crate::Fighter>(&roster)));
    let mut bench: Vec<crate::Fighter> = crate::std_core_list::Mut_List::<crate::Fighter>(crate::Fighter { name: String::from("Cy"), hp: 12i32, energy: 2i32 }, vec![]);
    crate::std_core_list::add_platform_::<crate::Fighter>(&mut bench, crate::Fighter { name: String::from("Dee"), hp: 6i32, energy: 7i32 });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. bench {}, front {} (a reading, not a handle)", crate::std_core_list::size_platform_::<crate::Fighter>(&bench), {
        let mut __proj__7_: &crate::Fighter = {
            let mut __pick4_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&bench, 0i32);
            if __pick4_.is_some() {
                let mut __pick4__6_ = __pick4_.unwrap();
                __pick4__6_
            } else {
                panic!("salvo: unreachable at main:223:65")
            }
        };
        __proj__7_.name.clone()
    }));
    let mut squad: Vec<crate::Fighter> = crate::std_core_list::List__T_TArray_::<crate::Fighter>(crate::Fighter { name: String::from("Ada"), hp: 30i32, energy: 4i32 }, vec![crate::Fighter { name: String::from("Bo"), hp: 8i32, energy: 9i32 }]);
    let __h3__: usize = crate::std_core_list::at_platform_(&squad, 0i32).expect("salvo: value is absent at main:235:32");
    squad[__h3__].hp = i32::wrapping_add(squad[__h3__].hp, 1i32);
    let mut n: i32 = crate::std_core_list::size_platform_::<crate::Fighter>(&squad);
    squad[__h3__].hp = i32::wrapping_add(squad[__h3__].hp, n);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. {} at {} after a read in the middle", {
        let mut __proj__10_: &crate::Fighter = {
            let mut __pick6_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&squad, 0i32);
            if __pick6_.is_some() {
                let mut __pick6__9_ = __pick6_.unwrap();
                __pick6__9_
            } else {
                panic!("salvo: unreachable at main:239:37")
            }
        };
        __proj__10_.name.clone()
    }, {
        let mut __proj__12_: &crate::Fighter = {
            let mut __pick7_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&squad, 0i32);
            if __pick7_.is_some() {
                let mut __pick7__11_ = __pick7_.unwrap();
                __pick7__11_
            } else {
                panic!("salvo: unreachable at main:239:82")
            }
        };
        __proj__12_.hp
    }));
    crate::heal({
        let __h4__: Option<usize> = crate::wounded(&squad);
        if __h4__.map(|__x_| &squad[__x_]).is_some() {
            let __h5__ = __h4__.expect("salvo: value is absent");
            &mut squad[__h5__]
        } else {
            panic!("salvo: unreachable at main:242:28")
        }
    });
    crate::rally_at::<i32>(&mut squad, &1i32, &mut |__a0_: &Vec<crate::Fighter>, __a1_: &i32| crate::std_core_list::at_platform_(__a0_, *__a1_));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. after the searches: {} {}", {
        let mut __proj__15_: &crate::Fighter = {
            let mut __pick9_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&squad, 0i32);
            if __pick9_.is_some() {
                let mut __pick9__14_ = __pick9_.unwrap();
                __pick9__14_
            } else {
                panic!("salvo: unreachable at main:247:57")
            }
        };
        __proj__15_.hp
    }, {
        let mut __proj__17_: &crate::Fighter = {
            let mut __pick10_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&squad, 1i32);
            if __pick10_.is_some() {
                let mut __pick10__16_ = __pick10_.unwrap();
                __pick10__16_
            } else {
                panic!("salvo: unreachable at main:247:97")
            }
        };
        __proj__17_.hp
    }));
    let mut i: i32 = 0i32;
    let mut j: i32 = 1i32;
    let __h6__: usize = crate::std_core_list::at_platform_(&squad, i).expect("salvo: value is absent at main:263:29");
    let __h7__: usize = crate::std_core_list::at_platform_(&squad, j).expect("salvo: value is absent at main:264:29");
    if crate::std_core_ref::Disjoint_qualifies_::<crate::Fighter>(&squad[__h7__], &squad[__h6__], &mut |__a0_: &crate::Fighter, __a1_: &crate::Fighter| crate::std_core_ref::disjoint(__a0_, __a1_)) {
        squad[__h6__].hp = i32::wrapping_add(squad[__h6__].hp, 1i32);
        squad[__h7__].hp = i32::wrapping_add(squad[__h7__].hp, 1i32);
        { let (__pm10__, __pm11__) = if __h6__ != __h7__ { let (__u8__, __w9__) = crate::seq::salvo_pair_mut(&mut squad[..], __h6__, __h7__).expect("salvo: value is absent"); (&mut (*__u8__), &mut (*__w9__)) } else { panic!("salvo: two handles to one element") }; crate::duel(__pm10__, __pm11__) };
        squad[__h6__].energy = i32::wrapping_add(squad[__h6__].energy, 100i32);
        squad[__h7__].energy = i32::wrapping_add(squad[__h7__].energy, 200i32);
    };
    if crate::std_core_index::Idx__Int_qualifies_::<Vec<crate::Fighter>>(i, &squad, &mut |__a0_: &Vec<crate::Fighter>| crate::std_core_list::size_platform_(__a0_)) {
        if crate::std_core_index::Idx__Int_qualifies_::<Vec<crate::Fighter>>(j, &squad, &mut |__a0_: &Vec<crate::Fighter>| crate::std_core_list::size_platform_(__a0_)) {
            crate::std_core_list::update::<crate::Fighter, ()>(&(), &mut squad, i, &mut |mut __leff0_, mut f| {
                f.energy = i32::wrapping_add(f.energy, 1i32);
            });
            crate::std_core_console::println__Str_(&__handle__2_, &format!("3. {} {} (total reads: `Idx` survived)", {
                let mut __proj__20_: &crate::Fighter = crate::std_core_list::get::<crate::Fighter>(&squad, i);
                __proj__20_.energy
            }, {
                let mut __proj__21_: &crate::Fighter = crate::std_core_list::get::<crate::Fighter>(&squad, j);
                __proj__21_.energy
            }));
        };
    };
    { let __q12__ = crate::std_core_list::at_platform_(&squad, i).expect("salvo: value is absent at main:288:35"); let __c13__ = __q12__; let __q14__ = crate::std_core_list::at_platform_(&squad, j).expect("salvo: value is absent at main:288:67"); let __c15__ = __q14__; crate::strike(&mut squad, __c13__, __c15__) };
    { let __q16__ = crate::std_core_list::at_platform_(&squad, i).expect("salvo: value is absent at main:291:35"); let __c17__ = __q16__; let __q18__ = crate::std_core_list::at_platform_(&squad, i).expect("salvo: value is absent at main:291:67"); let __c19__ = __q18__; crate::strike(&mut squad, __c17__, __c19__) };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. {} hp / {} energy after striking itself", {
        let mut __proj__27_: &crate::Fighter = {
            let mut __pick17_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&squad, 0i32);
            if __pick17_.is_some() {
                let mut __pick17__26_ = __pick17_.unwrap();
                __pick17__26_
            } else {
                panic!("salvo: unreachable at main:292:37")
            }
        };
        __proj__27_.hp
    }, {
        let mut __proj__29_: &crate::Fighter = {
            let mut __pick18_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&squad, 0i32);
            if __pick18_.is_some() {
                let mut __pick18__28_ = __pick18_.unwrap();
                __pick18__28_
            } else {
                panic!("salvo: unreachable at main:292:82")
            }
        };
        __proj__29_.energy
    }));
    let mut team: crate::Squad = crate::Squad { banner: String::from("Red"), members: crate::std_core_list::List__T_TArray_::<crate::Fighter>(crate::Fighter { name: String::from("Cy"), hp: 12i32, energy: 2i32 }, vec![crate::Fighter { name: String::from("Dee"), hp: 6i32, energy: 7i32 }]) };
    { let __q20__ = crate::std_core_list::at_platform_(&team.members, i).expect("salvo: value is absent at main:300:49"); let __c21__ = __q20__; let __q22__ = crate::std_core_list::at_platform_(&team.members, j).expect("salvo: value is absent at main:300:88"); let __c23__ = __q22__; crate::rotate(&mut team.members, __c21__, __c23__) };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. {}: {} {}", team.banner, {
        let mut __proj__33_: &crate::Fighter = {
            let mut __pick21_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&team.members, 0i32);
            if __pick21_.is_some() {
                let mut __pick21__32_ = __pick21_.unwrap();
                __pick21__32_
            } else {
                panic!("salvo: unreachable at main:301:60")
            }
        };
        __proj__33_.energy
    }, {
        let mut __proj__35_: &crate::Fighter = {
            let mut __pick22_: Option<&crate::Fighter> = crate::std_core_list::get_platform_::<crate::Fighter>(&team.members, 1i32);
            if __pick22_.is_some() {
                let mut __pick22__34_ = __pick22_.unwrap();
                __pick22__34_
            } else {
                panic!("salvo: unreachable at main:301:111")
            }
        };
        __proj__35_.energy
    }));
    let mut camp: crate::Camp = crate::Camp { supplies: 10i32, banners: crate::std_core_list::Mut_List::<String>(String::from("red"), vec![]) };
    crate::spend(&mut camp, 3i32);
    crate::hoist(&mut camp, String::from("blue"));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. supplies {}, banners {}", camp.supplies, crate::std_core_list::to_str::<String>(&camp.banners, &mut |__a0_: &String| format!("{}", __a0_))));
}
