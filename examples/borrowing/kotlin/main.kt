package salvo.main

data class Fighter(
    var name: String,
    var hp: Int,
    var energy: Int,
)

object __Codec_Fighter_ : salvo.WireCodec<Fighter> {
    override fun enc(v: Fighter, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
        salvo.IntCodec.enc(v.hp, out)
        salvo.IntCodec.enc(v.energy, out)
    }
    override fun dec(inp: salvo.WireIn): Fighter = Fighter(salvo.StrCodec.dec(inp), salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun named(roster: List<Fighter>, name: String): Fighter? {
    for (f in salvo.platform.std.core.list.each(roster)) {
        if (((f.name) == (name))) {
            return f
        }
    }
    return null
}

data class Window(
    var roster: List<Fighter>,
    var at: Int,
)

fun window(roster: List<Fighter>): Window {
    return Window(roster = roster, at = 0)
}

fun peek(w: Window): Fighter? {
    return salvo.std.core.list.getPlatform_(w.roster, w.at)
}

fun heal(f: Fighter) {
    f.hp = (f.hp + 10)
    null
    return
}

fun wounded(squad: List<Fighter>): Fighter? {
    for (f in salvo.platform.std.core.list.each(squad)) {
        if ((f.hp < 10)) {
            return f
        }
    }
    return null
}

fun<L> rallyAt(squad: List<Fighter>, l: L, get: (List<Fighter>, L) -> Fighter?) {
    salvo.main.heal(kotlin.run {
        val __pick1_: Fighter? = get(squad, l)
        when {
            (__pick1_ != null) -> {
                val __pick1__1_: Fighter = __pick1_!!
                __pick1__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:103:27")
            }
        }
    })
    null
    return
}

fun duel(a: Fighter, d: Fighter) {
    a.hp = (a.hp - 1)
    d.hp = (d.hp - 2)
    null
    return
}

fun strike(c: List<Fighter>, a: Fighter, d: Fighter) {
    a.energy = (a.energy - 1)
    d.hp = (d.hp - 2)
    null
    return
}

data class Squad(
    var banner: String,
    var members: List<Fighter>,
)

object __Codec_Squad_ : salvo.WireCodec<Squad> {
    override fun enc(v: Squad, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.banner, out)
        salvo.ListCodec(__Codec_Fighter_).enc(v.members, out)
    }
    override fun dec(inp: salvo.WireIn): Squad = Squad(salvo.StrCodec.dec(inp), salvo.ListCodec(__Codec_Fighter_).dec(inp))
}

fun rotate(members: List<Fighter>, from: Fighter, to: Fighter) {
    from.energy = (from.energy - 1)
    to.energy = (to.energy + 1)
    null
    return
}

data class Camp(
    var supplies: Int,
    var banners: salvo.platform.std.core.list.MutList<String>,
)

object __Codec_Camp_ : salvo.WireCodec<Camp> {
    override fun enc(v: Camp, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.supplies, out)
        salvo.MutListCodec(salvo.StrCodec).enc(v.banners, out)
    }
    override fun dec(inp: salvo.WireIn): Camp = Camp(salvo.IntCodec.dec(inp), salvo.MutListCodec(salvo.StrCodec).dec(inp))
}

fun spend(camp: Camp, n: Int) {
    camp.supplies = (camp.supplies - n)
    null
    return
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun hoist(camp: Camp, banner: String) {
    salvo.std.core.list.addPlatform_((camp.banners as salvo.platform.std.core.list.MutList<String>), banner)
    null
    return
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val roster: List<Fighter> = salvo.std.core.list.List__T_TArray_(Fighter(name = "Ada", hp = 30, energy = 4), mutableListOf<Fighter>(Fighter(name = "Bo", hp = 8, energy = 9)))
    val ada: Fighter = kotlin.run {
        val __pick2_: Fighter? = salvo.main.named(roster, "Ada")
        when {
            (__pick2_ != null) -> {
                val __pick2__3_: Fighter = __pick2_!!
                __pick2__3_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:192:39")
            }
        }
    }
    salvo.std.core.console.println__Str_(__handle__2_, "1. found ${ada.name}, hp ${ada.hp}")
    val names: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    salvo.std.core.list.addPlatform_(names, ada.name)
    salvo.std.core.console.println__Str_(__handle__2_, "1. copied out ${salvo.std.core.list.toStr(names, { __a0_ -> __a0_ })}")
    var w: Window = salvo.main.window(roster)
    w.at = 1
    salvo.std.core.console.println__Str_(__handle__2_, "1. window at ${w.at}: ${kotlin.run {
        val __proj__5_: Fighter = kotlin.run {
            val __pick3_: Fighter? = salvo.main.peek(w)
            when {
                (__pick3_ != null) -> {
                    val __pick3__4_: Fighter = __pick3_!!
                    __pick3__4_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:206:50")
                }
            }
        }
        __proj__5_.name
    }}")
    val pass: salvo.std.core.list.ListIter<Fighter> = salvo.std.core.list.iter(roster)
    val standing: salvo.platform.std.core.list.MutList<Fighter> = salvo.std.core.seq.filter__It_Fn_(Unit, pass, fun(__leff0_: Unit, f: Fighter): Boolean {
        return (f.hp > 10)
    }, fun(__fx0_: Unit, __a0_: salvo.std.core.list.ListIter<Fighter>): salvo.Union2<Fighter, salvo.std.core.iterator.Finished> {
        return salvo.std.core.list.next__ListIter_(__a0_)
    })
    salvo.std.core.console.println__Str_(__handle__2_, "1. ${salvo.std.core.list.sizePlatform_(standing)} of ${salvo.std.core.list.sizePlatform_(roster)} still standing")
    val bench: salvo.platform.std.core.list.MutList<Fighter> = salvo.std.core.list.Mut_List(Fighter(name = "Cy", hp = 12, energy = 2), mutableListOf<Fighter>())
    salvo.std.core.list.addPlatform_(bench, Fighter(name = "Dee", hp = 6, energy = 7))
    salvo.std.core.console.println__Str_(__handle__2_, "2. bench ${salvo.std.core.list.sizePlatform_(bench)}, front ${kotlin.run {
        val __proj__7_: Fighter = kotlin.run {
            val __pick4_: Fighter? = salvo.std.core.list.getPlatform_(bench, 0)
            when {
                (__pick4_ != null) -> {
                    val __pick4__6_: Fighter = __pick4_!!
                    __pick4__6_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:223:65")
                }
            }
        }
        __proj__7_.name
    }} (a reading, not a handle)")
    val squad: List<Fighter> = salvo.std.core.list.List__T_TArray_(Fighter(name = "Ada", hp = 30, energy = 4), mutableListOf<Fighter>(Fighter(name = "Bo", hp = 8, energy = 9)))
    var boss: Fighter = kotlin.run {
        val __pick5_: Fighter? = salvo.std.core.list.getPlatform_(squad, 0)
        when {
            (__pick5_ != null) -> {
                val __pick5__8_: Fighter = __pick5_!!
                __pick5__8_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:235:33")
            }
        }
    }
    boss.hp = (boss.hp + 1)
    val n: Int = salvo.std.core.list.sizePlatform_(squad)
    boss.hp = (boss.hp + n)
    salvo.std.core.console.println__Str_(__handle__2_, "2. ${kotlin.run {
        val __proj__10_: Fighter = kotlin.run {
            val __pick6_: Fighter? = salvo.std.core.list.getPlatform_(squad, 0)
            when {
                (__pick6_ != null) -> {
                    val __pick6__9_: Fighter = __pick6_!!
                    __pick6__9_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:239:37")
                }
            }
        }
        __proj__10_.name
    }} at ${kotlin.run {
        val __proj__12_: Fighter = kotlin.run {
            val __pick7_: Fighter? = salvo.std.core.list.getPlatform_(squad, 0)
            when {
                (__pick7_ != null) -> {
                    val __pick7__11_: Fighter = __pick7_!!
                    __pick7__11_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:239:82")
                }
            }
        }
        __proj__12_.hp
    }} after a read in the middle")
    salvo.main.heal(kotlin.run {
        val __pick8_: Fighter? = salvo.main.wounded(squad)
        when {
            (__pick8_ != null) -> {
                val __pick8__13_: Fighter = __pick8_!!
                __pick8__13_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:242:28")
            }
        }
    })
    salvo.main.rallyAt(squad, 1, { __a0_, __a1_ -> salvo.std.core.list.getPlatform_(__a0_, __a1_) })
    salvo.std.core.console.println__Str_(__handle__2_, "2. after the searches: ${kotlin.run {
        val __proj__15_: Fighter = kotlin.run {
            val __pick9_: Fighter? = salvo.std.core.list.getPlatform_(squad, 0)
            when {
                (__pick9_ != null) -> {
                    val __pick9__14_: Fighter = __pick9_!!
                    __pick9__14_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:247:57")
                }
            }
        }
        __proj__15_.hp
    }} ${kotlin.run {
        val __proj__17_: Fighter = kotlin.run {
            val __pick10_: Fighter? = salvo.std.core.list.getPlatform_(squad, 1)
            when {
                (__pick10_ != null) -> {
                    val __pick10__16_: Fighter = __pick10_!!
                    __pick10__16_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:247:97")
                }
            }
        }
        __proj__17_.hp
    }}")
    val i: Int = 0
    val j: Int = 1
    var a: Fighter = kotlin.run {
        val __pick11_: Fighter? = salvo.std.core.list.getPlatform_(squad, i)
        when {
            (__pick11_ != null) -> {
                val __pick11__18_: Fighter = __pick11_!!
                __pick11__18_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:263:30")
            }
        }
    }
    var d: Fighter = kotlin.run {
        val __pick12_: Fighter? = salvo.std.core.list.getPlatform_(squad, j)
        when {
            (__pick12_ != null) -> {
                val __pick12__19_: Fighter = __pick12_!!
                __pick12__19_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:264:30")
            }
        }
    }
    if (salvo.std.core.ref.Disjoint_qualifies_(d, a, { __a0_, __a1_ -> (__a0_ !== __a1_) })) {
        a.hp = (a.hp + 1)
        d.hp = (d.hp + 1)
        run { val __ap0_ = a; val __ap1_ = d; salvo.salvoApart(__ap0_, __ap1_, "main:268:9"); salvo.main.duel(__ap0_, __ap1_) }
        a.energy = (a.energy + 100)
        d.energy = (d.energy + 200)
    }
    if (salvo.std.core.index.Idx_qualifies_(i, squad, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
        if (salvo.std.core.index.Idx_qualifies_(j, squad, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })) {
            salvo.std.core.list.update(Unit, squad, i, fun(__leff0_: Unit, f: Fighter) {
                f.energy = (f.energy + 1)
            })
            salvo.std.core.console.println__Str_(__handle__2_, "3. ${kotlin.run {
                val __proj__20_: Fighter = salvo.std.core.list.get(squad, i)
                __proj__20_.energy
            }} ${kotlin.run {
                val __proj__21_: Fighter = salvo.std.core.list.get(squad, j)
                __proj__21_.energy
            }} (total reads: `Idx` survived)")
        }
    }
    salvo.main.strike(squad, kotlin.run {
        val __pick13_: Fighter? = salvo.std.core.list.getPlatform_(squad, i)
        when {
            (__pick13_ != null) -> {
                val __pick13__22_: Fighter = __pick13_!!
                __pick13__22_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:288:36")
            }
        }
    }, kotlin.run {
        val __pick14_: Fighter? = salvo.std.core.list.getPlatform_(squad, j)
        when {
            (__pick14_ != null) -> {
                val __pick14__23_: Fighter = __pick14_!!
                __pick14__23_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:288:69")
            }
        }
    })
    salvo.main.strike(squad, kotlin.run {
        val __pick15_: Fighter? = salvo.std.core.list.getPlatform_(squad, i)
        when {
            (__pick15_ != null) -> {
                val __pick15__24_: Fighter = __pick15_!!
                __pick15__24_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:291:36")
            }
        }
    }, kotlin.run {
        val __pick16_: Fighter? = salvo.std.core.list.getPlatform_(squad, i)
        when {
            (__pick16_ != null) -> {
                val __pick16__25_: Fighter = __pick16_!!
                __pick16__25_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:291:69")
            }
        }
    })
    salvo.std.core.console.println__Str_(__handle__2_, "4. ${kotlin.run {
        val __proj__27_: Fighter = kotlin.run {
            val __pick17_: Fighter? = salvo.std.core.list.getPlatform_(squad, 0)
            when {
                (__pick17_ != null) -> {
                    val __pick17__26_: Fighter = __pick17_!!
                    __pick17__26_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:292:37")
                }
            }
        }
        __proj__27_.hp
    }} hp / ${kotlin.run {
        val __proj__29_: Fighter = kotlin.run {
            val __pick18_: Fighter? = salvo.std.core.list.getPlatform_(squad, 0)
            when {
                (__pick18_ != null) -> {
                    val __pick18__28_: Fighter = __pick18_!!
                    __pick18__28_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:292:82")
                }
            }
        }
        __proj__29_.energy
    }} energy after striking itself")
    val team: Squad = Squad(banner = "Red", members = salvo.std.core.list.List__T_TArray_(Fighter(name = "Cy", hp = 12, energy = 2), mutableListOf<Fighter>(Fighter(name = "Dee", hp = 6, energy = 7))))
    salvo.main.rotate(team.members, kotlin.run {
        val __pick19_: Fighter? = salvo.std.core.list.getPlatform_(team.members, i)
        when {
            (__pick19_ != null) -> {
                val __pick19__30_: Fighter = __pick19_!!
                __pick19__30_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:300:50")
            }
        }
    }, kotlin.run {
        val __pick20_: Fighter? = salvo.std.core.list.getPlatform_(team.members, j)
        when {
            (__pick20_ != null) -> {
                val __pick20__31_: Fighter = __pick20_!!
                __pick20__31_
            }
            else -> {
                throw AssertionError("salvo: unreachable at main:300:90")
            }
        }
    })
    salvo.std.core.console.println__Str_(__handle__2_, "4. ${team.banner}: ${kotlin.run {
        val __proj__33_: Fighter = kotlin.run {
            val __pick21_: Fighter? = salvo.std.core.list.getPlatform_(team.members, 0)
            when {
                (__pick21_ != null) -> {
                    val __pick21__32_: Fighter = __pick21_!!
                    __pick21__32_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:301:60")
                }
            }
        }
        __proj__33_.energy
    }} ${kotlin.run {
        val __proj__35_: Fighter = kotlin.run {
            val __pick22_: Fighter? = salvo.std.core.list.getPlatform_(team.members, 1)
            when {
                (__pick22_ != null) -> {
                    val __pick22__34_: Fighter = __pick22_!!
                    __pick22__34_
                }
                else -> {
                    throw AssertionError("salvo: unreachable at main:301:111")
                }
            }
        }
        __proj__35_.energy
    }}")
    val camp: Camp = Camp(supplies = 10, banners = salvo.std.core.list.Mut_List("red", mutableListOf<String>()))
    val banners: salvo.platform.std.core.list.MutList<String> = camp.banners
    salvo.main.spend(camp, 3)
    salvo.std.core.console.println__Str_(__handle__2_, "5. supplies ${camp.supplies}, banners ${salvo.std.core.list.toStr(banners, { __a0_ -> __a0_ })}")
    salvo.main.hoist(camp, "blue")
    salvo.std.core.console.println__Str_(__handle__2_, "5. banners ${salvo.std.core.list.toStr((camp.banners as salvo.platform.std.core.list.MutList<String>), { __a0_ -> __a0_ })}")
}

