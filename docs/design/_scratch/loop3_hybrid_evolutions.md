# Loop 3 — Deep Class Hooks & the 6 Secret Hybrid Evolutions ("Chern's Crossbreeds")

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 3 (Collectibles, Mutated Flora, Living Cryptids, Hybrid Evolutions)
**Status:** Draft — feeds `03-COLLECTIBLES-AND-ASSETS.md`
**Inputs:** `DESIGN.md` §4 (Evolution Tree), `docs/design/01-DIAGNOSIS-AND-PILLARS.md` §2–§3, `docs/design/_scratch/loop2_kinetic_combat.md` (Layers 1–5, Perfect Bloom, Parry), `loop2_chain_engines.md` (Chains 1–8, GDL-1), `loop2_competitive_mastery.md` (§1 Style ranks, §2 Ley-Lines, §3 bounty heat), `LORE.md` §3 (luck layer), `crates/sim/src/config.rs`
**Design role:** Senior Class & Build-Craft Designer
**Golden threads:** Pillar 1 (Physics Lawyer), Pillar 2 (Recursive Engine, δ-bounded), Pillar 4 (Living rule-benders, discovered not instructed), Pillar 5 (Power is loud and self-endangering).

---

## 0. Design Intent & Hard Invariants

Diagnosis §1.8: the class tree is a stat ladder — nine boxes of bigger numbers. The fix is *not* ten more classes. It is two layers:

1. **A kinetic/chain hook per class (§1).** Every existing Lv 5/10/15 class gets exactly one signature interaction with the four "circulatory" systems (Knock-Surfing, Perfect Bloom, Ley-Lines, Climate Fever). One hook, not five: each class must have a *reason to be picked by a movement specialist, a rhythm specialist, a geometrician, or a thermostat gamer*, and a reason to be *countered differently*.
2. **Six secret hybrid evolutions (§3).** Mid-match transformations triggered by relic + mechanic chains. They are the "discovery, not instruction" payoff of Pillar 4 — and they are deliberately *cursed bargains*: every hybrid bends one rule and breaks one rule.

| # | Invariant | Rationale |
| :--- | :--- | :--- |
| H1 | **Hooks are free.** Class hooks cost no pips, no credits, no relics — they come with the class and are visible in the evolution banner (one line of flavor text, never a tutorial). | The 3-second surface promise is untouched; casuals never read past the stat line. |
| H2 | **Hybrids are earned mid-match only.** Unlock state (relic held, streak counters) is `crates/sim` deterministic state — same seed + inputs ⇒ same evolutions. Discovery *credits* persist to the Almanac (account, non-P2W); the *power* never persists. | Hard Gate 2 golden determinism; anti-P2W line from Loop 2 §5. |
| H3 | **Every hybrid follows GDL-1.** Every new transfer obeys δ ∈ [0.5, 0.7] with the C1 self-feed `0.85` where output refuels trigger. No hybrid multiplies income. | Pillar 2 law; tuning table §5. |
| H4 | **A hybrid is a trade, never an upgrade.** Each hybrid replaces the base class tier's passive set with a rule-bender AND a built-in vulnerability that a knowing opponent exploits cheaply (knowledge-only, no pip requirement — Loop 2 §2 counterplay rule). | Pillar 5. |
| H5 | **One transformation per player per match.** Secret evolution consumes the trigger relic and locks the evolution slot. | No hybrid-shopping. |
| H6 | **Casual invisibility of the *system*.** A player who never triggers one must be able to play 300 hours and never notice hybrids exist except as rare enemy silhouettes. No HUD element advertises them. | Loop 2 §1.4 casual-invisibility invariant, extended. |

**Why 6, why these 6:** each hybrid is the "completion" of one signature chain from Loop 2 — the chain engine's *player-scale* endpoint. Chains are base-scale (buildings, ground, bosses); hybrids are the answer to "what does *I*, the Sprout, become if I run this engine perfectly?" Each also resolves one of the six folklore archetypes in `LORE.md` that the base tree leaves unclaimed.

---

## 1. Deepening the 3 Core Lines — Kinetic/Chain Hooks

**Line identities (the one-sentence pitch per line):**
- **Guardian = the Anchor.** Momentum enters; it does not leave unchanged. Guardians convert hostile impulses into ground and armor — they are *anti-flow* specialists who weaponize other people's speed.
- **Bio-Engineer = the Grid.** They are the walking hub of Chains 1/3/7; their body is a node, their abilities are circuit breakers.
- **Stalker = the Thief.** They steal momentum, steal rhythm, and steal visibility; every Layer 1–5 tech is native to them.

Constants reused throughout: 30 TPS, walk `180` / sprint `320`, dash `540`/10-tick, momentum cap `480`, friction `0.78`, surf window 1 tick `±60°`, Perfect Bloom 6-tick `×1.5` + 50% Energy refund, Parry 5-tick `±45°`, Flow floor `260 u/s` / 90-tick window, Acid Rain `≥ 23.5°C` local, Gaia Bloom `< 18.0°C`, ley-line hop 2 overcharge at 3+ nodes.

### 1.1 Guardian Line (Anchor)

| Tier | Class | Kinetic / Chain Hook (name + exact rule) |
| :--- | :--- | :--- |
| Lv 5 | **🛡️ Warden** | **Rooting Parry (impulse conversion):** if a hostile impulse lands while the Warden's input is *neutral or opposing* the impulse (a "brace"), the impulse is **not applied to Warden's momentum**; instead `0.55 × impulse` is radiated outward as a 2-tile shockwave (12 `moveBy` class pushes + `10` dmg, GDL δ = 0.55). A Warden standing in a melee brawl is a spiked anvil — every enemy swing feeds a counter-shove. Tell: bark plates flash moss-green on brace. Counter: don't melee a braced Warden; shoot her (projectiles are unaffected by Rooting Parry — only Axe-Parry §3.2 deflects those, and Warden's melee cooldown makes parrying a real trade). |
| Lv 10 | **🌲 Grove Warden** | **Anchor Field (anti-flow zone):** the existing 8-tile `+25%` armor aura also doubles enemy momentum friction (`0.78 → 0.61`) and lowers the Wall-Slam threshold for *enemies only* from `240` to `200 u/s`. The Grove Warden's grove is a Flow graveyard — speed demons surf into his walls at slam speed. Tell: the aura renders as a faint ring of falling leaves; Flow players learn to route *around* it. Counter: it is 8 tiles and stationary — mortar it from 16, or bait the Warden out. |
| Lv 15 | **👑 Gaia Titan** | **Immutable Radiance (immunity weaponized):** knockback immunity upgraded — incoming hostile impulses are converted to a `0.5 ×` *radial* push on enemies within 2.5 tiles of the Titan (the hit *passes through* her and shoves everyone nearby; δ = 0.5). Pair with Anchor Field at Lv 15 tier: bosses slamming a Titan scatter their own escort. Tell: stone-skin shimmer on conversion. Counter unchanged: Gaia Titan cannot be slammed, but also cannot chase — kite her, kill her grid. |

- **Perfect Bloom interactions (line):** Warden's **Overgrowth** perfect release also heals allies (not just self) for `35 × 0.6 = 21` and matures saplings at 6-tile radius (was 5). Gaia Titan's **Titan Stomp** perfect release extends root `2.5 s → 3.5 s` and the 3 spawned saplings spawn as **Bramble-tier** (rooting flora, Chain 3). Rhythm-guardians scale from timing, not stats.
- **Ley-Line interaction (line):** Guardian `Space` abilities charge `25%` faster while standing inside a friendly Resonance Field interior (Solar Triangle / Grove Ring) — the geometrician-Guardian plants her triangle *where she fights*. (Charge-rate only; Perfect Bloom window is untouched at 6 ticks — rhythm stays honest.)
- **Climate Fever interaction (line):** during **Gaia Bloom**, Guardian heals from aura ticks convert at `1.2×` (the Bloom's blessing to its warden); during **Mega-Lumberjack alert (≥ 26°C)** the Guardian deals `+30%` damage to boss-faction entities — the world calls its champion when the endgame comes. Tell: crown-glow during alert; bounty heat unaffected (the bonus is loud but the Titan is already a target).

### 1.2 Bio-Engineer Line (Grid)

| Tier | Class | Kinetic / Chain Hook |
| :--- | :--- | :--- |
| Lv 5 | **⚙️ Bio-Engineer** | **EMP Harvest (kinetic debt siphon):** targets caught by **EMP Vine-Net** bank their *pre-stun momentum* into the nearest friendly Ley-Line node within 6 tiles as `Energy = 0.55 × (speed/32)` (a `480 u/s` Flow demon nets ~8 Energy; δ = 0.55, matching Cryo-Net debt math, Chain 6). Stun a speed-demon, your grid drinks him. Tell: a copper-green thread snaps from the victim to the node. Counter: break line-of-sight to the grid before the net lands, or kill the node (C3 exposed power). |
| Lv 10 | **🔋 Bio-Architect** | **Walking Node:** the Architect *is* a valid ley-line terminal node. Overcharge (Chain 1 hop 2) can terminate on the Architect herself: any turret within 6 tiles of her fires at overcharge cadence while ≥2 Solar nodes are also alive in the chain. The base becomes a *formation* that follows its general. Tell: the same golden arc, terminating at a sprite. Counter: she is a 200-HP fuse — one ley-line, one sniper. Killing her drops the whole terminal chain to hop 1. |
| Lv 15 | **💎 Eco-Mogul** | **Fever Forking (auto-armed hop 3):** during local Fever `≥ 23.5°C`, the Mogul's overcharged turret bullets fork Chain Lightning to 3 targets **without requiring Wet** (Fever substitutes the primer at δ = `0.5`, down from hop 3's normal `0.6`). Acid Rain over a Mogul grid turns it into an area-denial storm. Tell: fork lightning is blue-white and visible map-wide. Counter: the *same* counter as Chain 2 — cool the zone (TECH-2 cooling arrays, Gaia Surge) or fight dry and out of the grid's 16-tile envelope. |

- **Perfect Bloom (line):** Bio-Engineer's **EMP Vine-Net** perfect release widens the stun `2.5 s → 3.5 s` **and** doubles the EMP Harvest siphon Energy (0.55 → effective 0.55 × 2 on the *first* victim only — rhythm pays once, then decays as always).
- **Ley-Line (line):** the line *is* the ley-line interaction — siphon (Lv 5), terminal (Lv 10), forking (Lv 15) escalate the same Chain-1 engine one tier at a time, so a Bio-player's mastery curve is literally "learn the grid, then become it."
- **Climate Fever (line):** during **Smog Haze**, Bio-line structures absorb smog at `+15%` (stacking with Chain 1 hop 1's grid absorption) and the EMP disables enemy Solar nodes' absorption bonus for its duration — the Bio-Engineer fights the weather war *on the structure layer*, not the body layer. During **Gaia Bloom**, their structures photosynthesize: `+2 Energy/s` each (the payoff for keeping the world cold).

### 1.3 Stalker Line (Thief)

| Tier | Class | Kinetic / Chain Hook |
| :--- | :--- | :--- |
| Lv 5 | **🗡️ Raider** | **Momentum Pickpocket:** Razor Dash passing through a target **steals** its momentum: `vel_attacker += 0.6 × vel_victim` (impulse-chain class, §1 law; victim's momentum zeroed only of the stolen component). Dashing *into* a surfer, a recoil-glider, or a fleeing egg-carrier (Chain 8) is a theft, not just a hit. Tell: white speed-streak transfers visibly from victim to Raider. Counter: the same counter as everything Layer 3 — don't carry speed past a Raider; bait the dash first (its 8 s CD is the window). |
| Lv 10 | **🏹 Woodland Stalker** | **Dart Rhythm:** the dual Seed Darts' alternating fire counts as a *momentum tech* for Flow State (Layer 5) when landed within `±3 ticks` of the 12-tick cooldown boundary — the Stalker can hold Flow at range while kiting, not only while sprinting. (Flow's `260 u/s` floor still applies to *movement*; dart rhythm instead refreshes the 90-tick window, extending Flow's duration, never its floor.) Tell: dart streaks sync with the emerald Flow trail's pulse. Counter: Cryo-Net's doubled friction breaks the floor regardless of rhythm (Loop 2 §5.2 unchanged). |
| Lv 15 | **⚡ Apex Stalker** | **Predator's Extension:** camouflage-while-sprinting extends to **any tile within 2 tiles of Bramble/mutant flora** (Chain 3 corridors = stealth corridors), and each **Kill verb refreshes the Flow window to a fresh 90 ticks** (kill-chaining extends Flow exactly like it extends the style chain, §1.5). The Apex is invisible *and* fast *and* self-sustaining — the strongest feel in the game. Tell: camouflage shimmers against purple Bramble; an Apex in *your* bramble corridor is a knife in the dark. Counter: fire clears Brambles at `2×` speed (Chain 3 counter-language) — burn the corridor, the camouflage dies with it. |

- **Perfect Bloom (line):** Razor Dash perfect release grants the `×1.5` distance **and** refunds `10` Energy (mirroring the surf-dash refund, Loop 2 §1.3.4) — a rhythmic Raider chains three dashes per Energy bar where a masher gets two.
- **Ley-Line (line):** Stalkers are the *anti*-ley-line line: Seed Dart hits on a Solar node apply a `0.35` slow-flicker to the whole chain for 3 s (hop 2 overcharge suspends — the series circuit stutters). Weak, cheap, spammable — the Stalker's answer to geometrician bases is disruption, not demolition. Counter: LAW drones; a Stalker standing still to plink nodes is a parryable, snareable target.
- **Climate Fever (line):** during **any active climate event** the event tint extends the Apex's forest camouflage to *any* forest tile (Smog Haze / Acid Rain / Bloom murk = global stealth weather for the Apex only). Fever-surfing Openers (Loop 2 §4.3) are native Stalker play. Counter: the same discipline as Chain 2 — don't fight blind in the rain; fire/Bloom-clears and Grove Ring sway-spotting still reveal them.

### 1.4 Line identity check (anti-homogenization)

| | Guardian | Bio-Engineer | Stalker |
| :--- | :--- | :--- | :--- |
| Interacts with Knock-Surfing as… | the anvil (converts your surf into your slam) | the siphon (drinks your surf as Energy) | the thief (steals your surf) |
| Interacts with Perfect Bloom as… | team-rhythm (heals/root scale) | grid-rhythm (siphon doubles) | self-rhythm (Energy refunds) |
| Interacts with Ley-Lines as… | beneficiary (charge speed inside fields) | the node itself | saboteur (dart flicker) |
| Interacts with Climate Fever as… | the champion (anti-boss, Bloom-blessed) | the thermostat general (structure-layer war) | the weather ghost (event camouflage) |
| Hard counter to the line | projectiles at range, kiting | snipe the walking node / cool the zone | fire the corridors, net the rhythm |

No hook changes `WALK_SPEED`/`SPRINT_SPEED` or any Loop 2 constant — every hook is a *rule* on the existing momentum/chain/state layers, so the `[NETCODE_BUG]` and determinism gates are untouched by construction.

---

## 2. The Secret Evolution System (rules for all 6 hybrids)

**The fiction:** Leshy keeps six seeds that were never meant to sprout — crossbreeds of the Grove and the things that live at its edges. They only germinate when a Sprout's *actions* prove they can hold the shape. The Almanac records the discovery; the world never explains it.

1. **Trigger evaluation is tick-server-side** (`crates/sim`, inside `step.rs` ability/verb/kill resolution — reusing the Style-verb event stream from Loop 2 §1.6, so no new client trust surface). When a trigger condition completes, the player's evolution banner appears for that player only: a *whisper* variant — dark vignette, one line (`"The forest kept a seed for you."`), `Space` to accept, `E` to decline (declining is final for the match — some bargains are refused).
2. **Transformation consumes the trigger relic** (where a relic is required) and **locks the evolution slot**: the hybrid *replaces* the current class tier (a Lv 10 hybrid has Lv 10-tier stats; a Lv 15 trigger grants Lv 15-tier stats). Pips, level, XP, structures unchanged. Mid-match pivot, exactly the cure for Diagnosis §1.8.
3. **The silhouette is the tell (Pillars 4+5).** Every hybrid has a distinct sprite silhouette shift (§3, renderable specs) visible at any zoom — a hybrid is *never* mistakable for a base class. No name-tag color change needed; the shape is the warning.
4. **Broadcast rule:** transformation emits an event-feed line *only if* the transformed player is already bounty-visible (`Hunted`+ heat) or SSS-active — otherwise discovery stays private until witnessed. Power that stays quiet until it's used.
5. **Almanac feat on first discovery** (per account, persistent, cosmetic-only: a gilded Almanac page + a profile sigil). Never stat, never shop — H2.
6. **Death rules unchanged** (Loop 2 §3.1): hybrids drop their active relic if any, lose 30% credits, keep pips/level/hybrid. Hybrid persists for the match.
7. **Bot behavior:** AI bots never *seek* hybrid triggers (their utility AI can't hold the chains), but bots *react* to hybrid silhouettes: Raider bots gain a `+0.3` utility weight to hunt any hybrid (new prey profile) — the lobby's ecosystem learns to fear the crossbreeds without needing a tutorial.

---

## 3. The 6 Secret Hybrid / Corrupted Evolutions

Each entry: **Secret Unlock Trigger → Visual Silhouette Shift → Passive Rule-Bender → Active `Space` Ability Overhaul → Built-In Vulnerability.** All transfers carry their δ (H3); all vulnerabilities are knowledge-only counters (H4).

### 3.1 ⚡ *Vodyanoy Conductor* (Bio-Engineer + Volt-Birch + Ley-Line Overcharge)

*The water-sprite that got hold of the power line. The river learned to conduct.*

- **Secret Unlock Trigger:** Bio-line (Lv 10 Bio-Architect or Lv 15 Eco-Mogul) **holding the Volt-Birch relic** (Leshy's Curiosity: a birch wand that hums near ley arcs; passive — stores 1 arc charge when you stand in an Overcharge for 3 s) **personally fires a 3-fork Chain Lightning cascade** — i.e., an overcharged turret *they terminate as Walking Node* (§1.2) forks to 3 targets while they hold the stored charge. The moment the third fork lands, the wand sprouts.
- **Visual Silhouette Shift:** the sprite's leaf-canopy becomes a dripping reed-crown; body water-blue (`#4fa3d1`) with a constant ripple-decal underfoot; momentum trails render as *streamlines* instead of streaks. Carried charge shows as an orb of lake-light orbiting the reed-crown.
- **Passive Rule-Bender:** **The Riverbed Rule** — the Conductor *is* a ley-line node (inherits Walking Node) **and arcs route through her as a series node**: any Overcharge within 6 tiles of her may use her as its terminal *or* relay, extending chain reach by 6 tiles per relay. Wet is now *her* primer: she applies `1 Wet stack` to any enemy her arcs pass through (forks fork). She is immune to Wet.
- **Active `Space` Ability Overhaul:** **Riverbed Recital** (replaces EMP Vine-Net, 15 s CD): release the stored charge as a directed current along a chosen 8-tile line — every enemy on the line takes `45` dmg and Wet 2, chaining fork-to-fork at δ = `0.7` to enemies within 3 tiles of each other (max 6 targets). Perfect Bloom on Recital: the current also *heals* allies on the line for `0.6 × 45 = 27` (the river gives and takes).
- **Built-In Vulnerability:** **Freeze the River.** Cryo effects on the Conductor last **2× duration** (water freezes) and a frozen Conductor *shatters the whole relay chain she carries* — every Overcharge using her as relay drops to hop 1 simultaneously (the fuse is a person). Additionally, standing > 8 tiles from any friendly Solar for more than 3 s drains her stored charge to zero (the river dries). Counter-knowledge: net her during a Recital; the water-sprite pops and takes her grid with her.

### 3.2 ⛓️ *Koschei's Turncoat / Iron-Sapling* (Guardian + Hollow Needle + 3 Boss Kills)

*The Warden who hid his death where the Guild keeps its gold — and came back iron-toothed.*

- **Secret Unlock Trigger:** Guardian-line (Lv 10 Grove Warden or Lv 15 Gaia Titan) **holding Koschei's Hollow Needle** (Cursed Curiosity: `+15%` bounty heat while carried; passive — "your death hides in the needle") lands the **killing blow on 3 boss-faction entities** (Bulldozer Mech, CEO Polluter, or Mega-Lumberjack — Brutes do not count) *while carrying the Needle*. On the third boss's death-rattle the needle sinks into the Warden's chest and the bark turns to iron.
- **Visual Silhouette Shift:** bark becomes riveted rust-iron (`#6e3b1f` + `#808080` Guild palette); canopy reshapes into a blunt iron-mace silhouette; a bone-white needle pins the chest, quivering when the passive is off cooldown. Footsteps are metallic clangs (audio tell).
- **Passive Rule-Bender:** **The Deathless Bargain** — the first death each 90 s is *postponed*: instead of dying, the Iron-Sapling uproots into a **Hollow Egg** (immobile, invulnerable, helpless, 2.5 s) and re-sprouts at `50%` HP + Energy. Each postponed death pays the Toll: `+25` bounty heat and the next egg window lengthens by 1 s (the needle digs deeper — GDL C1-style escalation, `1.0 → 1.2 s → 1.44 s` effective vulnerability).
- **Active `Space` Ability Overhaul:** **Turncoat's Truce** (replaces Overgrowth / Titan Stomp, 20 s CD): for 8 s the Iron-Tooth Guild treats the Turncoat as *their own* — Lumberjack pathing ignores him entirely, and boss aggro is forcibly retargeted to the nearest *non-Guild* entity (the Pied-Piper verb, Loop 2 §5, as a class ability). Meanwhile his grove *rejects* him: his own trees' carbon sequestration inverts (`−4/s → +2/s` emissions) for the duration. He buys safety from the Guild with the forest's breath.
- **Built-In Vulnerability:** **The Golden Light.** Within 8 tiles of an enemy Golden Eco-Shrine's aura (or during its Gaia Surge), the Deathless Bargain is **suppressed** — a shrine-lit Turncoat dies the first death like anyone else — and his silhouette is *spotlit* to all players (minimap pulse). The counter is a structure every GROVE-3 player already owns; zero extra investment (H4). Secondary: the Needle's heat never decays below `Hunted` while transformed — the Turncoat is permanently bounty-visible.

### 3.3 🔥 *Zhar-Ptitsa Herald* (Stalker + Firebird Feather + Flow State SSS)

*The thief who stole rhythm from the firebird itself. Speed made permanent is speed made public.*

- **Secret Unlock Trigger:** Stalker-line (Lv 10 Woodland Stalker or Lv 15 Apex Stalker) **holding the Firebird Feather relic** (Curiosity: the luck layer's `10%` drop, *kept* instead of consumed — carrying it waives the Frenzy buff; the feather is spent only on transformation) **reaches SSS** (`6` distinct style verbs, live chain, Loop 2 §1.5) *while holding the Feather*. The feather ignites; the SSS broadcast becomes the transformation broadcast (`⚡ {Player} caught the Firebird` — the one case where discovery is public, because SSS already is).
- **Visual Silhouette Shift:** canopy reshapes into a swept-back ember-gold crest (`#ff7b25` + `#ffd700`); two ember *wing-streaks* trail whenever momentum > `200 u/s`; the Sprout's cast shadow gains a faint wing shape even at rest (renderable as a 2-part sprite overlay — no new rig).
- **Passive Rule-Bender:** **Emberblood** — while Flow State is active, Firebird Frenzy's `+35%` speed applies *permanently* (no 10 s timer — Flow is the timer; hard speed caps untouched). Her emerald Flow trail becomes an **ember trail** that ignites Brambles it crosses (Chain 3 fire counter-language — she burns corridors as she passes). Kill verbs refresh Flow (inherits Predator's Extension, §1.3).
- **Active `Space` Ability Overhaul:** **Dawn Crescendo** (replaces Razor Dash / Seed Burst, 10 s CD): a 5-tile arcing leap (parabolic, clears walls ≤ 2 tiles) landing in a `60` AoE dmg ember burst + local Fever `+1.0°C` (she carries summer with her). Perfect Bloom on Crescendo: the burst also **flash-burns** all Bramble/mutant flora in 3 tiles (denying her own cover-tech for the enemy — pure offense) and refunds 10 Energy.
- **Built-In Vulnerability:** **Rain on the Fire.** During **Acid Rain** (or any local Wet zone) the ember trail fizzles, Emberblood's speed bonus is halved, and **any Cryo hit instantly breaks Flow** (no Thorn-Skip conversion allowed — water kills the fire's rhythm). The Herald is the *most* climate-locked class in the game: a thermostat-literate opponent (Chain 2 player or a TECH-2 cooler) counters her with the weather itself. Her beacon never dims: bounty value stays at the SSS `2×` while transformed (the SSS rule inherits — loud forever).

### 3.4 🧙 *Baba Yaga's Apprentice* (Bio-Engineer + Witch's Toll + 3 Mutated Strains)

*The grid-general who went to the hut at the map's corner and came back with chicken legs and a debt.*

- **Secret Unlock Trigger:** Bio-line (Lv 10 or 15) **holding the Witch's Toll relic** (Cursed Curiosity: right-click a tree to pay `10` Biomass and hex it — hexed trees drop Volatile Biomass at `1.5×` rate; `+15` heat while carried) while **3 distinct Mutated Strains they caused are alive simultaneously** (Bramble Sapling via Chain 3, Fever-bloom via Chain 2, Fermented Spore-patch via Chain 7 — three *different* strains, forcing genuine cross-chain play). The third strain's first breath ratifies the apprenticeship.
- **Visual Silhouette Shift:** canopy tilts into a peaked **hut-roof hat** silhouette (dark shingle-blue `#3b4a5a`); root-feet visibly become chicken-claw stilts (2-part leg overlay, animated strutting at walk speed — the single most recognizable silhouette in the game); a mortar-and-pestle floats at her hip.
- **Passive Rule-Bender:** **The Hedge-Witch Rule** — (a) *mutant flora within 6 tiles obeys her*: enemy-owned Brambles and spore-pods in her aura flip ownership to her (they rooted in *her* hex — the counter-weapon to Chain 3 spam); (b) *planting becomes ranged*: Slot 1–5 placement may be **thrown** on a 6-tile gravity arc (the slurry-toss geometry, Chain 7) instead of placed underfoot — she landscapes from the tree line, never entering the killbox.
- **Active `Space` Ability Overhaul:** **Hut Stride** (replaces EMP Vine-Net family, 12 s CD): 3 s of striding — the chicken legs carry her at `sprint × 1.25` speed, **root- and snare-immune**, trampling for `25` dmg + destroying any Vine Snare or spore-pod she steps on (she kicks over the traps other players paid for). Perfect Bloom: the stride ends with a hut-*stomp* (`45` AoE + 6-tick stagger, scaled ×1.5 → `67`). The cackle is a 3-note WebAudio detuned arpeggio audible at 16 tiles.
- **Built-In Vulnerability:** **The Toll Compounds.** Every 30 s the relic auto-pays Baba Yaga: `10` Biomass, or — if biomass is zero — `10%` max HP (the debt is collected in flesh). Dying *in debt* (banners show her a coin-counter; enemies don't see it) adds `+3 s` respawn delay and **drops the Witch's Toll on the ground for anyone** (the creditor repossesses). Secondary: Chainsaw Brutes carry a `+0.5` utility weight to target her (iron-teeth folklore rivalry, and a loud gameplay tell — the Guild remembers whose iron bit whom).

### 3.5 ⛈️ *Perun's Storm-Warden* (Guardian + Acid Rain Parry Streak)

*The anvil who caught seven of the sky's own arrows and was handed the axe.*

- **Secret Unlock Trigger:** Guardian-line (Lv 10 or 15, **no relic required** — the only pure-skill hybrid) parries **7 projectiles during a single Acid Rain event** (7 successful Axe-Parries, Loop 2 §3.2, with no more than 2 consecutive whiffs allowed in the streak — drops to 5-with-zero-whiffs if events are rare in testing). The eighth bolt he'd have parried *stops mid-air* and becomes the axe.
- **Visual Silhouette Shift:** bark greys to storm-slate (`#5a6570`); canopy reshapes into a flattened oak-crest; a **lightning axe** (2-tone blue-white `#cfe8ff`/`#ffffff`) replaces the wood-axe silhouette in his right hand, crackling on every swing; static motes orbit him during rain.
- **Passive Rule-Bender:** **The Sky Answers** — during any rain-adjacent state (Acid Rain, Wet on self, or local Fever `≥ 23.5°C`), his parries fork `0.6×` lightning to the 2 nearest enemies within 5 tiles (parry *is* offense), and the parry window widens `5 → 7 ticks` (the storm slows what he sees). Immune to Wet. Outside wet states: passive dormant (window 5 ticks, no forks).
- **Active `Space` Ability Overhaul:** **Perun's Judgment** (replaces Overgrowth / Titan Stomp, 16 s CD): hurl the axe on a 10-tile parabola; on impact, a **thunderstrike** — `70` AoE dmg, every **Wet** enemy within 8 tiles takes `0.7×` chain lightning (δ per target), and the strike **flash-cools local Fever by `−1.5°C`** (the storm breaks the heat — the first *defensive* thermostat weapon; it can end a Chain 2 pyro's engine or deny a Catastrophe's edge). Perfect Bloom: cooldown refunds to 8 s.
- **Built-In Vulnerability:** **Grounded.** Standing on or within 2 tiles of any **enemy ley-line node or Resonance Field interior**, his forks arc into the grid instead of enemies (harmless discharge) and Judgment's chain radius halves — a Bio-Engineer's Solar placement is a literal grounding rod. The counter is *the most common building in the game* (H4). Secondary: permanent `+25%` boss aggro pull (thunder draws the big things); he is the boss-bait class whether he likes it or not.

### 3.6 🌑 *Chernobog's Blight-Root* (Any Lv 15 + Climate Catastrophe + Poison Thorn Chain)

*The black god's seed under the blackest sky. Whatever the class was, the blight remembers only the poison.*

- **Secret Unlock Trigger:** **any Lv 15 class** (Gaia Titan, Eco-Mogul, or Apex Stalker — the only cross-line hybrid) who, while the **Climate Catastrophe** event is live, completes a **5-hop Poison Thorn Chain**: 5 *distinct* entities poisoned by his poison sources (thorn walls, Domino shrapnel, spore-pods, Bramble roots — Chain 3/4/7 outputs) within one 6 s window (the Style-chain window; the event feed shows him a black bud icon per hop — a private progress bar he must *keep alive*). The fifth victim's exhale is the invocation.
- **Visual Silhouette Shift:** bark blackens to void-umber (`#1a1424`) with nightshade-purple canopy veins (`#5d2a6b`); the sprite emits a local **dimming vignette** (2-tile light-bleed — he is a hole in the world's light); root-feet trail black motes that sink into the ground.
- **Passive Rule-Bender:** **The Blight Ledger** — poison stacks he applies **stop decaying** (cap 6 stacks/victim as always) and **propagate on death**: a victim dying with ≥ 3 stacks spreads `0.5×` stacks to enemies within 3 tiles (plague arithmetic, GDL δ = 0.5 — an epidemic, never a pandemic; a second propagation hop carries 0.25, then the floor rule ends it). He is poison-immune and heals `0.5 ×` each poison tick dealt to enemies within 6 tiles. Outside climate events the Ledger is dormant (stacks decay normally for everyone).
- **Active `Space` Ability Overhaul:** **Black Blossom** (replaces the class `Space` ability, 14 s CD): detonate the Ledger — every poisoned victim takes `12 × stacks` immediately, and a **Blight-Root tendril field** sprouts at 3 chosen poisoned victims' positions (2-tile zones, 6 s: enemies inside are `0.4`-slowed and stack 1 poison/s). The ability has no effect with zero live stacks — Black Blossom is only as strong as the epidemic he is already running. Perfect Bloom: tendril zones root instead of slow.
- **Built-In Vulnerability:** **Gaia's Verdict.** Any **Gaia Bloom event** or a **Golden Shrine's Gaia Surge** instantly cleanses every stack he owns, *stuns him 1.0 s*, and burns him for `15%` max HP (the light scourges the dark — the most common positive event in a healthy match is his kryptonite; keeping the world cold *protects* him, giving him the exact opposite thermostat interest of everyone else, which is the point: Catastrophe-locked, Catastrophe-endangered). Secondary: his mere presence adds `+0.1°C/s` local Fever — the blight worsens the sky that birthed it, drawing Eco-Guardian bots and the world's disfavor to him (self-endangering by existence, Pillar 5).

---

## 4. Hybrid Interaction & Counter Matrix

| Hybrid ↓ hard-counter → | Vodyanoy | Turncoat | Herald | Apprentice | Storm-Warden | Blight-Root |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Vodyanoy Conductor** | — | arcs ignore Guild faction flip | wet-forks the fast | flips her spore-pods | **grounds his forks (lethal)** | dries the tendril fields (Energy zap) |
| **Koschei's Turncoat** | Guild aggro ignores her? no — her grids *shoot* him | — | boss-retarget crushes her trail | Truce steals her Brute escorts | Truce retargets the boss off him | boss-retarget into his plague |
| **Zhar-Ptitsa Herald** | freeze-fizzle beats her? **Crescendo melts — she burns wet nodes** | melt his iron (Fever +1/burst) | — | ignite her hexed groves | fire vs storm: his rain kills her Flow | **burn the blight (Bramble-clear language)** |
| **Baba Yaga's Apprentice** | hex his nodes → Volatile on his grid | hex iron: no effect (lore: iron wards hexes — immune) | aura-flip her spore-pods she rides? no — **snare-immune stride through her corridors** | — | hex his axe? no — rain powers him | **aura-flips his propagation pods** |
| **Perun's Storm-Warden** | **freeze + shatter her whole chain** | Judgment breaks his Truce (thunder retargets) | **rain ends her Flow (hard)** | trample her snares, cool her Fever | — | **flash-cool ends Catastrophe = her dormancy** |
| **Chernobog's Blight-Root** | poison his grid nodes | plague stacks ignore deathless egg (poison persists through) | poison halts her speed (cap pressure) | plague vs hex: distinct stacks coexist | stacks tick during his rain (he *wants* the storm) | — |

**Reading the matrix:** no hybrid is uncounterable, and every hard counter is a *different* knowledge axis (temperature, structure placement, faction timing, flora ownership). The intended rock-paper-scissors: **Storm-Warden > Herald > Apprentice/Terraform > Vodyanoy > Storm-Warden** (grounding), with Turncoat and Blight-Root as the wildcard/attrition pair that punish *ecosystem* play rather than dueling.

## 5. Tuning Ledger (δ and constants, for the Loop 5 balance critic)

| Value | Set here | H3 check |
| :--- | :--- | :--- |
| Warden brace conversion | `0.55 ×` impulse radiated | δ = 0.55 ✓ |
| EMP Harvest siphon | `0.55 × (speed/32)` Energy | matches Chain 6 debt ✓ |
| Fever Fork δ | `0.5` (Fever-substituted primer) | < wet-primed 0.6 ✓ |
| Momentum Pickpocket | `0.6 ×` victim velocity | chain-class ✓ |
| Vodyanoy Recital fork | `0.7` per fork, max 6 | hub-chain efficiency ✓ |
| Turncoat egg escalation | `+1 s` per postponed death (geometric) | C1-style ✓ |
| Herald speed | Frenzy `+35%` gated on Flow, all caps unchanged | no new cap needed ✓ |
| Witch's Toll debt | 10 biomass / 30 s, flesh fallback `10%` HP | economy-bounded ✓ |
| Storm-Warden parry fork | `0.6 ×` × 2 targets | ✓ |
| Judgment flash-cool | `−1.5°C` local (vs Gaia Surge's `−6°C`) | strictly weaker than Chain 2's tool ✓ |
| Blight propagation | `0.5` → `0.25` → floor(1) end | epidemic-bounded ✓ |
| Black Blossom | `12 × stacks` (max 72) + zones | sub-Titan-Stomp AoE ceiling ✓ |

## 6. Determinism & Implementation Notes (for the Rust worker, Loop 5)

1. `entities.rs`: `hybrid: Option<HybridKind>` (8-value enum incl. `None`), `hybrid_cooldowns`, per-hybrid counters (`brace_converted`, `egg_until`, `debt_biomass`, `poison_chain_progress: u8`, `parry_streak: u8`). All `Option`/small-int fields — snapshot cost ≤ 6 bytes/player.
2. `config.rs`: all §5 constants as `pub const` (single source of truth; no client-side magic numbers).
3. `step.rs` ordering: hybrid trigger evaluation runs *after* verb/kill resolution and *before* ability resolution in the fixed tick order documented in Loop 2 §6 — transformation is a state mutation like any other, covered by the golden determinism hash automatically.
4. `StepEvents`: add `HybridTransformed { player, kind }` (serde round-trip tests per Hard Gate 1). Client renders whisper banner locally; event feed line only under §2.4 broadcast rule.
5. Relic prerequisites (Volt-Birch, Hollow Needle, Witch's Toll, Feather-keep) are Pillar-4 `Leshy's Curiosities` specs — cross-referenced to the Loop 3 relics doc; this file owns only the *hybrid* side of their contracts.
6. Tests to port to `crates/sim/src/tests.rs`: `hybrid_trigger_deterministic` (same seed ⇒ same transformation tick), `vodyanoy_freeze_shatters_chain`, `turncoat_egg_suppressed_by_shrine`, `herald_flow_breaks_on_cryo`, `apprentice_debt_drops_relic`, `stormwarden_grounded_by_enemy_node`, `blight_root_gaia_cleanses`, `blight_propagation_decays_to_floor`.

## 7. Acceptance Criteria (what "done" means for this doc)

1. Every one of the 9 base classes has exactly one kinetic/chain hook interacting with all four systems (Knock-Surfing, Perfect Bloom, Ley-Lines, Climate Fever) — ✓ §1 tables + line bullet lists.
2. Every hook has a renderable tell and a knowledge-only counter — ✓ §1.
3. All 6 hybrids specified with Secret Unlock Trigger, Visual Silhouette Shift, Passive Rule-Bender, Active `Space` Overhaul, Built-In Vulnerability — ✓ §3.1–§3.6.
4. Every hybrid transfer δ ∈ [0.5, 0.7] with C1 where self-feeding — ✓ §5.
5. Determinism and snapshot cost bounded; test hooks named — ✓ §6.
6. Casual-invisibility invariant (H6) audited: zero HUD additions; the only new UI is the private whisper banner and private progress icons (Apprentice coin-counter, Blight-Root bud pips), all player-local.

## 8. Open Questions for Loop 3 Synthesis / Loop 5 Critic

- **Q1:** Storm-Warden's 7-parry-no-2-whiffs streak during Acid Rain: is Acid Rain frequency high enough for a Guardian to realistically attempt this per match, or should a "rain-adjacent" state (Wet self) count? (Leaning: keep strict — it should be rarest of the six, ~1 per several matches.)
- **Q2:** Turncoat boss-kill credit for the trigger — do redirected-boss kills (Chain 5 piper delivery where the wave kills it near him) count if he didn't hold the needle on the killing blow? (Leaning: killing blow must be his own; otherwise the Piper build feeds the hybrid for free.)
- **Q3:** Herald inherits SSS's `2×` bounty while transformed *forever* — is permanent double bounty too punishing at high heat, or exactly the Pillar-5 intended pressure? (Leaning: keep; her counters are weather-based, not hunt-based.)
- **Q4:** Blight-Root's "any Lv 15" cross-line access vs. line-locked hybrids — should Vodyanoy/Apprentice also open at Lv 15 cross-line as a second window? (Leaning: no — Chernobog is *the* wildcard by design; cross-line everywhere dilutes line identity.)
- **Q5:** Bot reaction weight `+0.3` to hunt hybrids (§2.7): needs playtest tuning against the headless arena assertions (`lumberjacks_killed > 10` must not collapse if bots divert).
