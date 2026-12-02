# Loop 3 Scratch — Leshy's Curiosities (Relics) & Grove Genetics (Mutated Strains)

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 3 (Collectibles, Mutated Flora) — scratch input for `03-COLLECTIBLES-AND-ASSETS.md`
**Status:** Draft
**Feeds:** Pillar 4 (Living Collectibles & Rule-Benders), Pillar 2 (Recursive Engine), Pillar 5 (Anti-Snowball)
**Reads as prerequisites:** `LORE.md` §3 (deterministic luck), `01-DIAGNOSIS-AND-PILLARS.md` §3, Loop 2 scratch (`loop2_chain_engines.md` Chains 1–8 + GDL, `loop2_competitive_mastery.md` §3 bounty/death-drops).

**Design law for this whole document — the "No Stat-Stick" rule:**
> Every Curiosity and every Strain must answer one question: *which rule of the game does this bend?* If the answer is "it makes a number bigger," it is rejected. Bends come in three flavors:
> **A. Rule-Writers** (change a law: cooldowns, ownership, targeting, gravity),
> **B. Weird Toys** (new verbs: riding shells, tollgates, chords),
> **C. Cursed Bargains** (power for a price with a *visible tell* and a *death-drop theft risk* — Pillar 5).
> All relic → chain outputs obey the Geometric Decay Law (`δ ∈ [0.5, 0.7]`, GDL-1, C1 self-feed `0.85`). All rolls use the existing seeded `self.rng` — determinism invariant unchanged.

---

## 1. Leshy's Curiosities — 1-Slot In-Match Relics

### 1.0 The Relic Frame (shared rules, implementation contract)

| Rule | Spec |
| :--- | :--- |
| **Slot** | Exactly **1 active relic** per Sprout. Picking up a second swaps instantly (old one drops at your feet, 90 s ground despawn). |
| **Voluntary drop** | Non-cursed relics: instant drop key (`Q`). **Cursed relics require a 2 s "Break the Bargain" channel** (rooted, loud, interruptible by damage) — you can't hot-potato away your own curse. |
| **Death drop** | Always drops on death (per `loop2_competitive_mastery.md` §3.1) — killing the holder is the **only** reliable way to take a relic. Ground relic despawn 90 s. |
| **Heat (bounty ledger)** | Every cursed relic adds **+1 to +4 heat/s** while carried (per-relic value below) — the hot-potato decay from §3.2/§3.3. |
| **Rarity & drop weights** | `Rare 60% / Epic 30% / Legendary 10%` on any relic roll. Drop sources: **Lucky Stump jackpot** (25% roll, `LORE.md` §3.3) has a 20% chance to award a relic *instead of* the 1/4 jackpot; **tree-fell** `0.8%`; **Chainsaw Brute kill** `3%`; **CEO Polluter kill** `40%`; **Mega-Lumberjack first-death** guaranteed; **Golden Egg delivery** (`+8` credits *or* relic roll, holder's choice at delivery — Chain 8 joint); **Living Cryptids** (Loop 3 doc). |
| **Snapshot/wire** | Additive: `relic: Option<RelicId>` on Sprout snapshot + 5 new `StepEvents` variants (`RelicPickedUp`, `RelicDropped`, `RelicProc`, `BargainBroken`, `StrainCrossBred`). Old clients ignore unknown fields. Constants in one `config.rs` `RELIC_*` block. |
| **Determinism tests** | Each relic's proc must be covered by (a) seeded statistical test ±0.3%, (b) golden determinism hash, (c) `headless_bot_arena_3000_ticks` perf unchanged (all procs O(1)). |

Rarity icons in HUD: a small curiosity icon floats above the hotbar center slot with rarity glow (silver / gold-violet `#ffd700`+`#9b59b6` / ember `#ff7b25`). Relic *procs* render as gold floating text per `LORE.md` §3 shared juice.

---

### 1.1 Koschei's Hollow Needle 🪡 — *Legendary / Cursed Bargain (C)*

> *His death is in the needle. Whoever holds it cannot die — only be bankrupted.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Mega-Lumberjack first death (guaranteed) · CEO Polluter kill 40% · Legendary relic rolls. |
| **Rule-Bending Effect** | **Death Refusal.** On lethal damage, you do not die: you stay in place with **30% HP, rooted 5 s** ("stagger"), and instead lose **100% of carried Carbon Credits and 60% of Wood** (the needle takes your fortune, not your life — Koschei's economy, inverted). Golden Egg being carried still drops at 100% value (Chain 8 unaffected — the egg is not *yours* to save). Cooldown: one refusal per 30 s; a second lethal hit inside cooldown kills normally. |
| **Cursed Downside / Tell** | While held, **max HP is halved** (your life is hidden elsewhere, so your body is hollow). **Tell:** a red thread tied to your finger trailing to a spinning needle orbiting you; every refused death *cracks* the needle audibly (5 cracks max → relic shatters and is gone). Heat: **+4/s** — the Guild wants its master's death back. |
| **Chain Synergy (Loop 2)** | **Chain 5 (Piper):** deliberately tank the Brute's smash *while knock-surfing* — you deliver the boss and survive the handoff with the needle. **Chain 8 (Goose):** the ultimate thief build — steal the egg, get "killed" at the doorstep, bank nothing but stay alive to try again (tempo loss, not death loss). **Bounty:** refusing death spikes heat +80 instantly — "unkillable" paints you. |

### 1.2 Firebird Feather 🔥 — *Legendary / Cursed Bargain (C)*

> *The lucky drop (LORE.md §3.2) is the scent of the feather. This is the feather itself.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Legendary relic rolls · Golden Egg delivery choice · Firebird cryptid molt (Loop 3 cryptids doc). |
| **Rule-Bending Effect** | **You are a walking torch.** The §3.2 Firebird Frenzy buff duration is **doubled** (10 s → 20 s) for you and Frenzy drop chance for you is `10% → 20%`. You leave a permanent **ember trail** (2-tile-wide, 4 s lifetime): allies standing in it heal **5 HP/s**; **enemies take 8 DPS**; the trail **+0.2°C/s local Fever** wherever it burns. |
| **Cursed Downside / Tell** | Your own flora burns: **your** saplings, Brambles, and Volatile Biomass within 1 tile of your body take **1 HP/s and can ignite** (your trail is friendly-fire on Chain 3/7 tech — you cannot safely stand in your own grove). You glow on the minimap at all times (16-tile gold marker). Heat: **+3/s**. Tell: golden aura ring + ember trail + phoenix-tail particle flare — visible map-wide. |
| **Chain Synergy (Loop 2)** | **Chain 2 (Pyro):** you *are* a mobile micro-climate — walk a lap around a rival's tree-line to spike their local Fever past 23.5°C and breed spore-blooms on *their* ground. **Chain 7 (Ferment):** your trail cooks Volatile Biomass on the ground (allied or dropped enemy biomass) without a Ley-Line. **Chain 3 counter:** fire clears Brambles at 2× — you are the counter-weapon *and* its victim. |

### 1.3 Leshy's Compass 🧭 — *Epic / Rule-Writer (A)*

> *The forest lord guides the lost — and misguides them.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Lucky Stump relic rolls · Epic relic rolls. |
| **Rule-Bending Effect** | Your **minimap is replaced by a single golden needle** pointing at the highest-value loot on the map (priority: loose relic > Golden Egg > bounty Most-Wanted target > active cryptid > richest Lucky Stump cluster). You gain **+12% move speed only while moving within 30° of the needle direction** (the lost-wanderer's path). Lucky Stump jackpot chance for you: `25% → 40%`. |
| **Cursed Downside / Tell** | **Leshy's mischief:** every 20 s, for exactly 3 s, the needle *lies* — it points at the nearest Lumberjack wave spawn instead (the forest lord cannot resist). The needle floats above your head **and is readable by enemies** — everyone can see which way you're being guided. Heat: +1/s. Tell: bobbing brass compass; a soft "tick-tick" as it rotates. |
| **Chain Synergy (Loop 2)** | **Chain 8 (Goose):** the needle always points at the egg/carrier — the compass is the *hunter's* relic; pair it with the Firebird speed tech for the chase build. **Chain 5 (Piper):** the 3 s lie doubles as a free wave-director radar (you always know where the next spawn lurks for delivery planning). |

### 1.4 Echoing Acorn 🌰 — *Rare / Weird Toy (B)*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Tree-fell 0.8% · Rare relic rolls. |
| **Rule-Bending Effect** | **Every ability you cast (Space) is echoed once, 1.0 s later, at δ = 0.65× strength** (GDL-1 compliant, fixed δ) — echo replays from your *current* position with your *current* aim (a re-aimable second cast: fire the first blind, aim the echo). Echo costs **10 Energy**; below 10 Energy the echo fizzles with a spark and **stuns you 0.5 s** (the acorn's hollow thud). |
| **Cursed Downside / Tell** | The echo is **loud**: a resonant "hooo" audible at 12 tiles reveals your position through any concealment. Your combo-chain verbs count echoes as separate verbs for the Eco-Combo Rank system (`loop2_competitive_mastery.md` §1) — mastery rating inflates, which itself is a visible-tell for opponents who read ranks. Heat: 0 (not cursed). Tell: ghost-acorn afterimage trailing your abilities. |
| **Chain Synergy (Loop 2)** | **Chain 3 (Terraform):** echo a Seed Mortar barrage = 8 shells → 8 echoes at 65% sprout chance — double-density corridor seeding. **Chain 2 (Pyro):** echo the shrine's Gaia Surge (the -6°C flash-cool fires twice at 0.65× = -3.9°C, total window extended) — the flash-cool heist becomes a *sustained* cool. **Chain 4 (Domino):** echo the felling swing — a second directional crash 1 s after the first. |

### 1.5 Witch's Toll 🚧 — *Epic / Cursed Bargain (C) — Weird Toy*

> *Baba Yaga's bridge has a price. Both directions.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Lucky Stump (Baba Yaga's hut-stumps roll relics at 2× weight, per `LORE.md` §1 hut cameo) · Epic relic rolls. |
| **Rule-Bending Effect** | Stand still 1.0 s to plant a **Tollgate Rune Ring** (3-tile radius, lasts until you move away 8+ tiles or 60 s). Any *enemy* crossing the ring is **"charged": 15% of their carried Wood/Biomass/Credits teleports to you** and they are slowed 0.5 s (chicken-leg runes clutch their ankles). Only one gate at a time. |
| **Cursed Downside / Tell** | **Rent:** Baba Yaga collects **1 Carbon Credit every 10 s** while held; if your credits hit 0, the witch takes **5 Wood/s** until you Break the Bargain (2 s rooted channel) or die. Toll collections emit a **cackle audible at 14 tiles**. Heat: +2/s. Tell: rotating chicken-leg rune circle; a small hut-silhouette charm swinging from your belt. |
| **Chain Synergy (Loop 2)** | **Chain 8 (Goose):** plant your gate on the known delivery path — every converging hunter pays you tribute; the egg *carrier* crossing pays 15% of accrued carry-credits (taxing the heist). **Chain 3 (Terraform):** Bramble corridor + tollgate at the far end = a gauntlet where the escape route itself farms you. **Chain 6 (Cryo-Net):** the 0.5 s toll-slow primes the ≥1-slow requirement for flash-freeze nets. |

### 1.6 Hourglass Bark ⏳ — *Rare / Rule-Writer (A)*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Tree-fell 0.8% · Rare relic rolls. |
| **Rule-Bending Effect** | **Your personal time runs fast; your grove's time runs slow.** All *your* action cooldowns tick at **0.7× duration** (chop 0.5 s → 0.35 s, ability cooldowns ×0.7, build-place interval ×0.7, Break-Bargain channel 2 s → 1.4 s). Meanwhile **trees you plant grow at 0.5× speed** (stages ×2 duration) and **buffs on you expire 1.3× faster** (Frenzy 20 s → 15.4 s with the feather). |
| **Cursed Downside / Tell** | **Your trees live in your past** — you are a tempo monster who cannot build an economy; the relic forces a raider playstyle on a builder pick. Enemies who chop your slow-growing saplings gain +50% XP from them (the forest resents stolen time). Tell: bark-plated skin texture + sand particles trickling *upward* from your feet. Heat: 0 (cost is built-in, not heat). |
| **Chain Synergy (Loop 2)** | **Chain 4 (Domino):** 0.35 s chop cadence = fell-cascade setups twice as fast — this is *the* Domino relic. **Chain 1:** turret fire-rate is structural (unaffected — the bark only bends *your* clock, never your buildings'). **Combo Rank §1:** faster verb cadence widens the 6 s chain window per verb — top pick for SSS-rank chasing. |

### 1.7 Bottled Acid Cloud ☠️ — *Rare / Weird Toy (B)*

> *Weather you can carry.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Rare relic rolls · first Acid Rain event of a match drops 2 bottles at random contested map points (announced by event feed). |
| **Rule-Bending Effect** | **Weather-to-weapon conversion.** Throw the bottle (6-tile gravity arc): a 3-tile-radius **acid cloud persists 12 s**, applying **1 Wet + 1 Poison stack/s** to enemies inside. The bottle **refills only by standing in actual Acid Rain** (3 s per refill — you must *harvest the sky* mid-event). |
| **Cursed Downside / Tell** | The bottle **leaks**: you trail a faint acid mist that deals **1 HP/s to your own planted flora within 1 tile** — you cannot walk your own grove while carrying it. Tell: green swirling vial on your hip + hissing drip particles behind you. Heat: +1/s. |
| **Chain Synergy (Loop 2)** | **Chain 1 hop 3:** your cloud is the on-demand **Wet primer** for Ley-Line chain-lightning forks — the bottle turns any turret grid into an area-denial engine on *your* schedule. **Chain 6 (Cryo-Net):** Wet → flash-freeze — LAW-players will kill for this bottle. **Chain 2:** cloud adds +0.3°C/s local Fever (acid is acidic). |

### 1.8 Overclocked Chainsaw Tooth ⚙️ — *Epic / Cursed Bargain (C)*

> *You stole the Guild's efficiency. The Guild files a repossession.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Chainsaw Brute kill 3% · Epic relic rolls. |
| **Rule-Bending Effect** | **Your melee chops CLEAVE.** Every chop hits **all targets in a 1.25-tile melee arc** (players, Lumberjacks, trees, structures) at full damage — chop a player standing in front of a tree and both take the axe. Each additional entity hit by one swing yields **+1 Wood** ("Guild efficiency"). Chops deal **2× damage to structures**. |
| **Cursed Downside / Tell** | **The personal manhunt:** while held, every Lumberjack wave spawn adds **+1 hunter that paths only to you** (a wave-director targeting override — `observe_count` untouched, matching Chain 5's constraint). Guild kills grant **zero loot/drops** while you hold their iron (they die to reclaim it, not to feed you). Tell: an **iron jaw-plate** on your sprite + a chainsaw snarl on every swing audible at 10 tiles. Heat: +3/s. |
| **Chain Synergy (Loop 2)** | **Chain 5 (Piper):** you *are* an aggro magnet — your personal hunter is a leash you can knock-surf and deliver into rival bases (the tooth turns Chain 5's noise mechanic into a guaranteed escort). **Chain 4 (Domino):** cleave-fell 3 half-HP Ancients with one directional swing — triple cascade setups. **Chain 8:** hunters ignore the goose-carrier while you hold the tooth — a bodyguard's relic. |

### 1.9 Singing Birch Bark 🎵 — *Rare / Weird Toy (B)*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Tree-fell 0.8% (birch-colored trees only — client renders ~15% of wild trees as silver birch) · Rare relic rolls. |
| **Rule-Bending Effect** | **Knockback chords.** Every knockback impulse (given or received) within 6 tiles of you "plays a note" (a visible ripple + tone). **3 distinct notes within 3 s = a Chord:** you release a radial 4-tile shockwave — **60 damage + a 0.8-tile `moveBy` shove on everyone hit**, outbound knockback at δ = 0.65 (GDL-1; the chord's echo decays into the shove). |
| **Cursed Downside / Tell** | **The bark never stops singing.** A constant faint tune reveals your position at **16 tiles through fog** and pings a minimap note-icon every 5 s. Enemies within 6 tiles gain **+10% move speed toward you** (the song lures — fish school toward it). Tell: birch-white patch on your back + floating musical notes. Heat: 0 (the song is the tell). |
| **Chain Synergy (Loop 2)** | **Chain 5 (surf):** knock-surfing *through* a fight = 3 notes in 2 s = automatic Chord — the surfing build's detonator. **Chain 4 (Domino):** thorn-shrapnel bursts are 12–18 knockback impulses in your radius — one cascade auto-charges 3 chords (bounded: GDL rule 2 takes the single worst δ, so chord output from shrapnel is 0.5×, not 0.5ⁿ). **Chain 8 (Goose):** bodyguard-surfing a carrier past you feeds your chords — chase fights are concerts. |

### 1.10 Upside-Down Acorn 🙃 — *Epic / Rule-Writer (A)*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Epic relic rolls · Golden Ginkgo strain harvest bonus (§2 — strains and relics cross-pollinate). |
| **Rule-Bending Effect** | **Your physics is inverted.** (1) All your mortar/thrown projectiles ignore line-of-sight (fly over walls on high inverted arcs). (2) **Your melee knockback PULLS instead of pushes** — enemies are dragged 1.5 tiles *toward* you (a hook). (3) Your own Seed Mortar recoil pushes **you** backward 1 tile per shot (recoil-gliding: mortar as a movement tool). |
| **Cursed Downside / Tell** | **Inversion is symmetric:** incoming knockback also pulls you **into** the attacker (you cannot knock-surf *away* — Chain 5's core defensive move is disabled for you). You cannot be knock-surfed by allies either (Chain 8 relay tech is off). Tell: **your sprite renders vertically flipped, always** — the most unmistakable tell in the game; your shadow points the wrong way. Heat: +1/s. |
| **Chain Synergy (Loop 2)** | **Chain 4 (Domino):** the pull-hook drags enemies *into* the aimed fall line — the acorn converts the cascade from "dodge the line" to "be dragged under it." **Chain 3:** over-the-wall mortar seeding behind enemy lines without LOS. **Chain 5 (inverted):** recoil-glide is your *only* impulse tech — a distinct, awkward, masterable movement dialect. |

### 1.11 Perun's Lightning Jar ⚡ — *Legendary / Weird Toy (B)*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Legendary relic rolls · **Vodyanoy Mirror duel** (two mirror-holders trading reflections, below) · Volt-Birch strain mature-harvest bonus. |
| **Rule-Bending Effect** | **Damage taken becomes ammunition.** The jar stores up to **3 charges**; you gain 1 charge whenever you take a hit from any electrical/Ley-Line source (turret bullet, arc fork, Chain-1 grid zap, boss AoE) — the hit still damages you, but the jar drinks it. **Discharge (Space, overwrites ability):** a straight 12-tile lightning bolt, **80 damage per charge**, applying 1 Wet stack per charge to everything struck. |
| **Cursed Downside / Tell** | At **3 full charges the jar leaks: 2 HP/s** until discharged (a literal hot-potato clock), and you take **+15% damage from all electrical sources** while it stores anything (the jar overcharges eagerly — it *wants* to be hit). Tell: blue-white crackling jar + constant arcs to the ground + a rising electrical hum (reuses Chain 1's hum mixing). Heat: +2/s at full charge, 0 otherwise. |
| **Chain Synergy (Loop 2)** | **Chain 1 (Ley-Line) — the trap:** deliberately stand in an *enemy* ley-line's arc forks to farm charges off their grid, then discharge the bolt *through their wet clumps* — their own chain-3 wet-primer forks your discharge into them (single worst δ = 0.6 per fork, GDL rule 2). **Chain 6:** your discharge's Wet stacks are freeze-bait for allied SWAT nets. **Chain 2:** discharge in Acid Rain = instant 3-wet field. |

### 1.12 Mirror of Vodyanoy 🪞 — *Epic / Cursed Bargain (C)*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Epic relic rolls · Weeping Willow of Rusalka strain harvest bonus. |
| **Rule-Bending Effect** | **The reflection takes the bullet.** While you carry ≥1 **Wet stack**, all incoming *projectile* damage (turret bullets, mortar shells, drone lasers, Fork lightning) is **reflected at δ = 0.6× to the nearest enemy within 6 tiles** (chain-legal reflection — the attacker shoots their own neighbor), and you take only **70%** of the original. Reflections that hit a Wet enemy can re-reflect (bounded: max 2 bounces, each at 0.6×). |
| **Cursed Downside / Tell** | **Water clings to the mirror's keeper:** all Wet stacks on you last **2× as long** — your shield is also your vulnerability: you are the *perfect freeze-bait* for Chain 6's Cryo-Nets (the LAW counter-build exists precisely for you). Vodyanoy's jealousy: while Wet you gain no benefit from Solar auras (the water spirit hates the sun). Tell: shimmering water-film halo + constant drip. Heat: +1/s. |
| **Chain Synergy (Loop 2)** | **Chain 6 (duel):** Mirror-holder vs. Cryo-Netter is the flagship relic-counter matchup — netter wants you wet (easier freeze), you want to stand in *their* Acid Rain primed allies (reflection bait). **Chain 1:** reflect arc-forks back into the ley-line's own wet clumps. **Chain 7:** enemy Slurry goop (Wet+Poison) primes *you* — reflect the follow-up turret volley into their clumped push. |

### 1.13 Yaga's Stupa 🛷 — *Epic / Weird Toy (B) — original*

> *Baba Yaga flies in a mortar. Now, so do you.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Baba Yaga's hut-stump Lucky rolls (2× weight, §1.5) · Epic relic rolls. |
| **Rule-Bending Effect** | **Artillery as transport.** Your own Seed Mortar shells become **rideable**: click your in-flight shell to board it (16-tile flight, full steering on the descent arc). Dismount on impact with a **1.5-tile landing AoE: 30 damage + knockback** — you arrive with the seeds (Chain 3 rides shotgun). Riders keep relic effects active mid-flight (Firebird trail from the sky = a burning flyover). |
| **Cursed Downside / Tell** | **Yaga flies it her way:** a seeded **15% chance the shell's direction inverts mid-flight** (deterministic — the same seed always betrays the same flight; masters learn their match's betrayal pattern). The mortar "does not spare its passenger": you take **25% of your own landing AoE** (7 damage). Riding = maximally loud: whistle + spark trail + minimap arrow. Heat: +1/s while airborne. |
| **Chain Synergy (Loop 2)** | **Chain 3:** the ride-in terraformer — you and 2 sprout-saplings arrive inside their wall-line simultaneously. **Chain 8 (Goose):** the only egg-delivery method faster than the 4-minute despawn clock — but the carrier can't use the hotbar, and boarding requires hotbar interaction... the *carrier's ally* rides shotgun as air support instead (deliberate: the stupa is the bodyguard relic, not the thief's). **Chain 5:** a mid-air Brute smash shockwave can be surfed *from the stupa* — the 480+ u/s ceiling move. |

### 1.14 Domovoi's Hearth-Debt 🏠 — *Epic / Cursed Bargain (C) — original*

> *The house spirit keeps your home — for rent.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Epic relic rolls · Ironbark Oak strain mature-harvest bonus. |
| **Rule-Bending Effect** | **Structures you own self-repair 2 HP/s** (a tiny bearded wisp sweeps your base) — including mid-siege. Your Solar Panels gain +25% HP. The Domovoi also **auto-collects rubble in a 4-tile radius of your buildings** (60% of value, matching TECH-2's collection rate — relic replaces the pip for non-TECH builds). |
| **Cursed Downside / Tell** | **The sulk:** if any of your structures is *destroyed* while held, the Domovoi sulks for **60 s**: all repairs stop, your build costs +50%, and the wisp visibly sits on your roof crying (a public "this base is soft right now" flag — enemies see the sulk icon). Rent: 1 credit/30 s per structure beyond your first 6 (greedy overbuild feeds the house spirit). Tell: orbiting wisp + sweeping-broom particles + cozy hearth-glow on your buildings. Heat: 0 (the sulk is the cost). |
| **Chain Synergy (Loop 2)** | **Chain 1 (Ley-Line):** repair keeps the series circuit alive — one broken panel normally kills the grid; the Domovoi tanks through single-target snipes (counterplay shifts to burst, not chip — a defined rock-paper-scissors). **Chain 5 (Piper):** rubble auto-collection taxes delivered bosses' wreckage under your towers. **Chain 8:** bank shrines protected by active repair survive the smash-and-grab window. |

### 1.15 Rusalka's Silk Ribbon 🎀 — *Epic / Cursed Bargain (C) — original*

> *The drowned maiden wants company. Her ribbon disagrees with your attackers.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Epic relic rolls · Weeping Willow of Rusalka strain harvest bonus · Rusalka cryptid encounter (Loop 3 cryptids). |
| **Rule-Bending Effect** | **The vengeance tether.** Any enemy who melees you while you hold the ribbon gets **tangled: rooted 1.0 s and dragged 2 tiles toward you** (the pull direction inverts their aggression — they fall *into* your space). Works on Lumberjacks (a Brute tangled mid-swing loses its wind-up). Tangle cooldown 3 s per attacker. |
| **Cursed Downside / Tell** | **The ribbon weeps.** If you stand still >3 s, the ribbon tries to keep you: you are **rooted 1.5 s and dragged 3 tiles toward the nearest Wet zone** (Rusalka wants you by the water — Acid Rain cells, slurry goop, Willow auras all count). You leave a permanent visible tear-trail (position leak at 10 tiles). Tell: pale blue ribbon on your wrist + lullaby hum + tear-drip particles. Heat: +2/s. |
| **Chain Synergy (Loop 2)** | **Chain 4 (Domino):** tangle-drag attackers *under the aimed fall line* — with the Upside-Down Acorn's pull-hook this is a full "gravity well" build. **Chain 6:** thawers running to free a frozen ally get tangled inside the shatter-burst radius. **Chain 5:** a surfing piper who melees you mid-surf is yanked off their leash-line — the anti-surf relic. **Counter-note (GDL rule 2):** a single worst-δ applies if both Ribbon and Acorn pulls intersect. |

### 1.16 Kupala's Midnight Fern 🌿 — *Legendary / Cursed Bargain (C) — original*

> *On Kupala Night the fern blooms for one breath — and it blooms out of you.*

| Field | Spec |
| :--- | :--- |
| **Drop Source** | Legendary relic rolls · **Gaia Blossom Cherry strain** mature-harvest bonus · Golden Ginkgo + Cherry dual-aura overlap (§2.2 rare event). |
| **Rule-Bending Effect** | **Instant genetics.** Planting a sapling (slot 1) has a **30% chance to bloom directly into a random Mature Strain tree** (rolls uniformly from §2's strain table — skip 18–30 s of growth and the recipe hunt). Your GROVE-pip effects run at **+50% efficacy** (GROVE-1 growth `3.5 s → 2.9 s` effective). Blessed Golden Saplings (`LORE.md` §3.4) always bloom into a strain when this procs. |
| **Cursed Downside / Tell** | **The fern flowers from your own life force:** every strain bloom **steals 25 XP** (can de-level you below evolution gates — your class evolution can *revoke*, a real cursed bargain; it never drops below level 1). Your body ages: max HP -10 per bloom (recovers 1 HP/s of it slowly, min floor 40 HP). Tell: a black fern with a white flower at your shoulder, drifting luminous pollen that enemies can track at 12 tiles. Heat: +3/s. |
| **Chain Synergy (Loop 2)** | **Chain 3 (Terraform):** mortar-sprout + fern = a 30% chance each seed lands as a *mature hostile flora* — the aggression build's jackpot. **Chain 2 (Pyro):** fast strain access = fast Volt-Birch/Spore-Cash mutation economies (fever-zone flora). **§2 feedback:** strains that grant relic-drop bonuses (Ginkgo→Acorn, Willow→Ribbon/Mirror, Cherry→Fern) make the fern the *relic engine* — the recursion is deliberate and GDL-bounded (bloom → strain → relic roll → bloom chain carries C1's 0.85 self-feed). |

### 1.17 Relic quick-reference table

| # | Relic | Rarity | Class | Rule bent | Heat/s |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Koschei's Hollow Needle | Legendary | Cursed | death → bankruptcy | +4 |
| 2 | Firebird Feather | Legendary | Cursed | you = weather source | +3 |
| 3 | Leshy's Compass | Epic | Writer | minimap→needle, +speed on-path | +1 |
| 4 | Echoing Acorn | Rare | Toy | every ability echoes @0.65 | 0 |
| 5 | Witch's Toll | Epic | Cursed | movement tax ring | +2 |
| 6 | Hourglass Bark | Rare | Writer | personal cooldown time 0.7× | 0 |
| 7 | Bottled Acid Cloud | Rare | Toy | weather → throwable | +1 |
| 8 | Overclocked Chainsaw Tooth | Epic | Cursed | melee cleaves; +1 personal hunter | +3 |
| 9 | Singing Birch Bark | Rare | Toy | knockbacks build chords | 0 |
| 10 | Upside-Down Acorn | Epic | Writer | knockback polarity inverted | +1 |
| 11 | Perun's Lightning Jar | Legendary | Toy | damage taken → stored bolt | +2 (full) |
| 12 | Mirror of Vodyanoy | Epic | Cursed | projectiles reflect when wet | +1 |
| 13 | Yaga's Stupa | Epic | Toy | mortar shells rideable | +1 (air) |
| 14 | Domovoi's Hearth-Debt | Epic | Cursed | structures self-repair; sulk risk | 0 |
| 15 | Rusalka's Silk Ribbon | Epic | Cursed | melee attackers tangled+dragged | +2 |
| 16 | Kupala's Midnight Fern | Legendary | Cursed | plants bloom into strains, XP cost | +3 |

---

## 2. Grove Genetics — Mutated Botanical Strains & Cross-Breeding

### 2.0 The Cross-Breeding Frame (implementation contract)

> **Parents** are the two existing flora lines (all byte-identical stages from `DESIGN.md` §4): the **Grove line** (Sapling → Young → Mature → Ancient World Tree) and the **Golden line** (Sapling → … → Golden Eco-Shrine), plus any existing **Strain** (strains cross-breed with base trees but **strain × strain never yields a strain** — GDL-ecology: mutations don't stack mutations; they yield a random *parent* sapling at 0.5× growth speed, a deliberate dud that keeps the map from becoming a mutant monoculture).

| Rule | Spec |
| :--- | :--- |
| **Adjacency** | Two **Mature+** parents of *different* lineages within **2.0 tiles** of each other (center-to-center, Chebyshev) form a **Breeding Pair**. |
| **Seeded chance** | Each Breeding Pair rolls once per **10 s of co-existence**: `self.rng.next_f64() < 0.06` → cross-breed, **only if the pair's midpoint climate condition is satisfied** (per-recipe, §2.1). Deterministic — same seed, same forest. |
| **Mortar trigger** | A Seed Mortar shell (or Yaga's Stupa landing) that **sprouts within 2 tiles of both parents** skips the roll: **guaranteed instant cross-breed** on sprout (the shell is the pollinator — Chain 3's terraforming doubles as a genetics accelerator; the 25% sprout chance still applies *before* the guaranteed breed). |
| **Fusion** | Both parents are **consumed**; the hybrid sprouts at the pair's midpoint as a **Stage-3-equivalent Strain** with its own HP/yield/aura table (§2.2). Full strain maturity (aura at full power) after **12 s** of "rooting." |
| **Caps (map integrity)** | Max **6 live strains per player**, max **3 per 16×16-tile region** (fourth breeding pair in a saturated region yields the dud described above). Strain auras do not stack with themselves (single worst-δ rule, GDL-1 rule 2). |
| **Fire clears flora** (one counter-language, Chains 3/7) | All strains burn at **2× rate**; Charcoal Bonsai is the sole fire-immune strain (it *is* fire). |
| **Events** | `StrainCrossBred { pos, strain }` → client: soil-burst + strain-specific bloom animation + one-shot leitmotif (per-strain audio.js synth patch — Loop 3 assets doc). |

### 2.1 The Cross-Breeding Recipe Table

*(Climate conditions reference the Loop 2 local micro-climate overlay: 16-tile-radius local Fever reading, not the lagging global meter. `Fever` = local °C.)*

| # | Parent A | Parent B | Climate / Position Condition | → Hybrid Strain |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Mature Grove Tree | Mature Grove Tree | `Fever ≥ 26.0°C` (deep World-Fever zone; spore-bloom or boss-burn territory) | **Ironbark Oak** |
| 2 | Mature Grove Tree | Mature Grove Tree | **Gaia Bloom** active locally (`Fever < 18.0°C` during the event) | **Gaia Blossom Cherry** |
| 3 | Ancient World Tree | Golden Eco-Shrine tree | Any temp; both parents **blessed** (`LORE.md` §3.4) or pair inside a Shrine aura | **Golden Ginkgo** |
| 4 | Sapling (any line) | — *(no second parent)* | Sapling within **3 tiles of a Poison Thorn Wall** (yours or an enemy's — Chain 3 hop 2; mortar-sprouted saplings roll instantly) | **Bramble-Thorn Sapling** |
| 5 | Mature Grove Tree | Mature Grove Tree | Pair midpoint within **2 tiles of a Solar Capacitor** or inside a live Ley-Line arc (Chain 1) | **Volt-Birch** |
| 6 | Mature Grove Tree | Mature Grove Tree | `Fever ≥ 23.5°C` **and** ≥1 spore-pod within 4 tiles (Chain 2 hop 1 zone) | **Spore-Cap Ash** |
| 7 | Mature Grove Tree | Mature Grove Tree | `Fever ≤ 15.0°C` local (post-Gaia-Surge flash-cool zone or TECH-2 cooling array overlap) | **Frost-Pine** |
| 8 | Mature Grove Tree | Young Grove Tree | A **Sprout died within 4 tiles in the last 10 s** (any cause — blood feeds the roots) | **Blood-Alder** |
| 9 | Mature Grove Tree | — *(single parent, burned)* | Parent reduced to ≤20% HP **by fire/CEO burn/Catastrophe**, then survives 10 s smoldering | **Koschei's Charcoal Bonsai** |
| 10 | Golden Eco-Shrine tree | Mature Grove Tree | **Acid Rain** active locally (`Fever ≥ 24.0°C` during rain) and a **Rusalka cryptid** has passed within 8 tiles in the last 30 s (Loop 3 cryptids; without the cryptid, recipe 10 cannot fire — it is the rarest) | **Weeping Willow of Rusalka** |

*Deliberate asymmetry: recipes 4, 9, and 10 break the two-mature-parents pattern (wall-mutation, fire-scar, cryptid-crossing) so that **three different playstyles** (terraformer, pyro, cryptid-hunter) each own a private genetics door — discovery is per-style, not one shared grind.*

### 2.2 The Ten Strains (stats, building-mutations, tells, counterplay)

**Building mutation rules (shared):** each strain's aura (radius per strain, from tree center) applies its mutation to **friendly, enemy, and neutral buildings alike** — flora does not take sides (consistent with Chain 3's symmetric wall-mutation). A building under strain mutation shows a visible tint/overgrowth overlay. One building takes only its *single nearest* strain's mutation (no stacking). All aura outputs obey GDL: any chain hop out of a strain aura carries δ per §1.2 of Loop 2.

| Strain | HP / Yield / Sequester | Aura (radius) | **Building Mutation** | Tell | Counterplay |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Ironbark Oak** 🌳 | 600 HP · yield 24 🪵 · sequester 2× | 4 t | Structures in aura gain **+40% HP** — bark grows over them; but their **build/place interval ×1.5** (the bark grows over your hands too) | slate-grey plated trunk, metallic creak | burn (2× flammable despite the name — dry bark), or mortar the pair before fusion |
| **2. Gaia Blossom Cherry** 🌸 | 300 HP · yield 10 🪵 + 4 🌿 · sequester 3× | 6 t | **Heals all buildings 1 HP/s** (petal fall mends); **Eco-Turrets in aura fire healing-pollen bolts at allied Sprouts** (5 HP per hit) instead of 40% of their shots — DPS traded for sustain | pink canopy, drifting petals, soft chime | chop it (300 HP is soft); fire clears the petals for 8 s (heal off) |
| **3. Golden Ginkgo** ✨ | 450 HP · yield 15 🪵 + **+2 ⚡ per harvest** · sequester 2× | 5 t | **Solar Capacitors in aura gain +50% Energy/s** (golden photosynthesis); **Shrines in aura lay Golden Eggs 25% faster** (45 s → 33.75 s — Chain 8 accelerator) | gold fan-leaves, sparkle motes | the loudest money tree — bounty magnet; egg-hunters path to it; burn loses the sparkle (yields revert 60 s) |
| **4. Bramble-Thorn Sapling** 🌵 | 120 HP · yields 8 🌿 *(biomass, not wood)* · sequester 0.5× | 1.5 t (aggression, not aura) | (Per Chain 3 hop 3, unchanged + new:) **adjacent Poison Thorn Walls gain +50% HP and +1 root duration (0.8 s → 1.2 s)** — walls and brambles co-mutate | purple-black thorned canopy, crack-hiss | walk (never sprint); fire 2×; drone/turret snipe (low HP) |
| **5. Volt-Birch** ⚡ | 350 HP · yield 12 🪵 · sequester 1× | 6 t | **Every building in aura becomes a Ley-Line relay node** (Chain 1 arcs can route *through* buildings, not only Solars — grids gain redundancy); **Eco-Turrets in aura +10% projectile speed** | white bark with cyan vein-flicker, ozone smell (particle) | fire (dry birch — 3× flammable, the most burn-vulnerable strain); or exploit C3: shoot the tree, the routed arcs die with it |
| **6. Spore-Cap Ash** 🍄 | 280 HP · yield 6 🪵 + 6 🌿 volatile *(counts as Volatile Biomass, Chain 7)* · sequester −0.5× (**emits** +0.3 smoke/s) | 5 t | **Walls in aura grow spore-pods** (Chain 2 hop 1): anything that destroys the wall bursts 3 poison stacks in 2 tiles — demolishing walls becomes a trap; **Mortars in aura fire spore-laced shells** (+1 poison on AoE hit) | grey canopy with chartreuse fungal caps, popping sounds | fire clears pods instantly; LAW drones sterilize at range; don't chop its walls with melee |
| **7. Frost-Pine** ❄️ | 400 HP · yield 12 🪵 · sequester 1.5× | 5 t | **Buildings in aura drag local Fever −0.5°C/s each** (living air-conditioning, stacks with TECH-2 arrays — the Pyro counter, Chain 2 counterplay ②); **turrets in aura gain Cryo-shots** (0.4×/1.0 s slow on hit — mini Chain 6 primer, no freeze) | pale blue needles, frost mist, creaking cold | burn is *weakened* here (wet wood, 1× rate) — counter is the axe (400 HP) or Fever-pushing the zone back over 16°C to stun the aura 10 s |
| **8. Blood-Alder** 🩸 | 380 HP · yield 12 🪵 + **+10 XP per harvest** · sequester 1× | 4 t | **Police Stations/Eco-Ranger Outposts in aura: drones gain lifesteal** (20% of drone damage heals the nearest allied Sprout — the Watch drinks); *enemy* buildings in aura get **−15% repair** (bleeding scaffolds) | dark red bark, red sap drips, low heartbeat drum when enemies near | it fed on a death to spawn — deny the recipe by not dying near enemy groves (positioning); fire 2× |
| **9. Koschei's Charcoal Bonsai** 🔥 | 500 HP · yield 20 🪵 · sequester **−1.0× (emits +1.0 smoke/s — the anti-tree)** · **fire-immune** | 3 t | **Turrets in aura gain +25% fire rate but overheat: 15% of their shots stagger them 0.5 s** (Guild overclock — Chain 1 hop 2 stacks *once*, GDL saturation); **all other buildings in aura lose 5% max HP** (char rot) | black skeletal twisted trunk, ember glow, smoke column visible at 20 tiles — the most visible object in the game | it *is* the counter to fire builds; counter it by... not fire: melee (its 500 HP resists bullets 25%); or exploit the tell — it marks its owner's position map-wide |
| **10. Weeping Willow of Rusalka** 💧 | 320 HP · yield 10 🪵 + 3 🌿 · sequester 2× | **8 t** (the largest aura — `SHRINE_AURA_TILES`) | **All buildings in aura gain water-film**: they count as **Wet** for Chain 1 hop 3 (incoming arc-forks fork *off* them), and take 20% less fire damage; **Shrines in aura charge Gaia Surge 30% faster** (Chain 2 hop 3 — the flash-cool heist's home tree); enemy Cryo-nets on buildings?? — buildings can't be netted; instead **SWAT drones in aura fire cryo-tinted bolts** (apply the 0.4× slow) | cascading pale-green fronds, dripping threads, faint lullaby | fire 1.5×; the wet-film also primes *your own* buildings for enemy Chain-1 forks — it is a double-edged aura by design (GDL rule 2 worst-δ applies) |

### 2.3 Strain → Chain synergy map (the circulatory joints)

| Strain | Feeds (Loop 2) | Countered by |
| :--- | :--- | :--- |
| Ironbark Oak | Chain 1 (panel survivability = grid integrity), Domovoi relic (repair + bark = fort turtle) | fire, pre-fusion mortar snipe |
| Gaia Blossom Cherry | Chain 2 (heal + Surge), Kupala's Fern (relic source) | chopping, petal-burn |
| Golden Ginkgo | Chain 8 (egg cadence + income), Perun/Acorn relic sources, GROVE pip economy | bounty pressure (loud), burn |
| Bramble-Thorn | Chain 3 (the core), Chain 7 (Volatile Biomass source) | walking, fire, LAW sterilization |
| Volt-Birch | Chain 1 (relay redundancy + turret speed), Perun's Jar (charge farming near arcs) | fire 3× (deliberately the softest) |
| Spore-Cap Ash | Chain 2 (fever-spore loop), Chain 7 (biomass), wall-demolition traps | fire, ranged |
| Frost-Pine | Chain 2 counterplay (the anti-Pyro), Chain 6 primer (cryo-shots) | Fever-push stun, axe |
| Blood-Alder | Chain 6 (drone lifesteal policing), XP economy (level-5 rush openers, §4.1 mastery) | positioning discipline |
| Charcoal Bonsai | Chain 2 (deliberate smoke spike — the Pyro's furnace), Chain 5 (aggro magnet/bait) | melee, its own giant tell |
| Weeping Willow | Chain 1 (wet-film forks), Chain 2 (fast Surge), Chain 6 (cryo bolts), Mirror/Ribbon relic sources | fire, fork-turnabout (its own primer used against it) |

### 2.4 Ecology balance guardrails

1. **Sequester ledger must stay net-negative for the Guild:** total strain sequestration (worst case: 6 strains × 3× Cherry = a strong −smoke/s) is bounded by the per-player cap of 6; the Charcoal Bonsai is the only net-emitter and is capped 1 per player. No composition can out-sequester a single CEO Polluter's +20/s — climate warfare stays *deliberate* (Chain 2), never passive-win.
2. **Yield ceiling:** best-case strain farm (Ginkgo ×6) yields ~102 🪵+⚡ per harvest cycle vs. 6 Ancients at 72 — a ≤1.4× economic edge that costs: recipe hunt time, cap of 6, map-visible tells, and burn vulnerability. Strains buy *optionality*, not income snowball (Pillar 5).
3. **The dud rule (strain × strain):** mutation stacking is structurally impossible; cross-breeding two strains returns a base sapling at half growth speed — greed literally wastes the parents.
4. **Determinism:** the breeding roll, recipe satisfaction, and mortar-trigger all read `self.rng` only; a `strain_crossbreed_determinism_test` asserts identical forests across two seeded worlds after 10,000 ticks.

---

## 3. Acceptance Criteria for this scratch (what "done" means)

1. All 16 relics specify Name, Rarity/Drop Source, exact rule-bend with numbers, cursed downside + visible tell, and ≥1 named Loop 2 chain joint (✓ §1.1–1.17).
2. Zero stat-sticks: every relic bends a rule (write/toy/bargain taxonomy, §0) — audited: none is a pure multiplier (✓; the +12% compass speed and +50% GROVE efficacy riders are attached to rule-bends, never standalone).
3. All 10 strains have a recipe (parent×2 + climate condition) and a **building mutation** with numbers (✓ §2.1–2.2).
4. Every relic/strain output passing into a Loop 2 chain declares its δ or inherits the single-worst-δ rule (✓ per-entry).
5. Every tell is renderable (needle, flipped sprite, ember trail, frost runes, sulk icon) and every cursed bargain has a death-drop theft loop (✓ §1.0).
6. Sim hooks identified for Loop 5 integration: relic procs + breeding rolls → seeded statistical tests, determinism hash extension, `headless_bot_arena_3000_ticks` perf neutrality (O(1) procs, capped pair scans at 10 s cadence).

## 4. Open Questions for Loop 3 review

- **Q1:** Firebird Feather's ember-trail Fever (+0.2°C/s) — per-trail-segment or per-burning-tile? (Leaning: per unique burning tile, capped 10 tiles, so trail-laps can't stack a death spiral.)
- **Q2:** Should the Chainsaw Tooth's personal hunter scale with wave tier (Brute-tier hunter at Mech timing)? (Leaning: fixed Regular-tier hunter — the relic is a pressure tool, not a boss delivery service.)
- **Q3:** Is Weeping Willow's recipe 10 too rare (needs Acid Rain *and* a cryptid flyby)? (Leaning: keep rare — it is the two-relic-source strain; if playtests show <1 per 50 matches, relax to Acid-Rain-only.)
- **Q4:** Kupala's Fern XP-steal de-leveling — revoke a class evolution mid-fight? (Leaning: yes, but only below the gate at the *moment* of bloom, never mid-ability-cast; a revoked evolution refunds 50% of the pip cost as credits.)
- **Q5:** Strain aura radius for Willow (8 t) equals `SHRINE_AURA_TILES` — do overlapped Willow+Shrine auras interact? (Leaning: no stacking, single worst-δ per GDL rule 2; the Surge-charge bonus is the only additive exception and is capped at 30%.)
