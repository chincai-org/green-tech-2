# Loop 2 Scratch — Balance Math Guardrails, Tuning Tables & Anti-Frustration Rules

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 2 (Chainable Mechanics & Skill Ceiling) — internal scratch math
**Status:** Draft for fold into `02-CHAIN-MECHANICS-AND-MASTERY.md`
**Parent doc:** `01-DIAGNOSIS-AND-PILLARS.md` (Pillar 2 *Recursive Engine*, Pillar 5 *Anti-Snowball*)

**Purpose:** Pillar 2 says chains are legal, visible, and bounded by "geometric decay (`0.5×–0.7×` per hop, never infinite)". This document pins the exact constants so the spec never has to say "approximately" where a bot-farm playtest will say "you forgot". Everything below is written against the real constants in `crates/sim/src/config.rs`, `crates/sim/src/economy.rs`, and `crates/protocol/src/lib.rs` (seed values cited inline).

The governing theorem of the whole document:

> **The Exploit Budget Invariant.** For any chain engine a player can build, `Σ(output hop i) ≤ BaseOutput × (1 − d^(N+1)) / (1 − d)` where `d = 0.6` and `N = 4`. With those numbers the *theoretical* ceiling is `2.12×` the single-shot output of the entry move, and the *practical* ceiling (humans can't land 5-frame windows) is ~`1.6×`. Design target: a mastered engine should feel `1.5–2×` as strong as mashing, never `3×+`.

---

## 1. Geometric Proc-Chain Decay & Cycle Prevention

### 1.1 The Chain Ledger (per-hit chain ID tracking, à la Risk of Rain 2)

Every proc-generating hit in the sim carries a **chain record** attached to the damage/impulse event:

```text
ChainRecord {
    chain_id:  u32,        // globally unique, from the sim RNG stream (deterministic)
    depth:     u8,         // 0 for the initiating (player-authored) hit
    source_id: EntityId,   // entity that emitted this hit
    origin_id: EntityId,   // the player-authored root of the chain
}
```

Rules (hard invariants — each maps to an assert in `crates/sim/src/tests.rs`):

1. **Player-authored attacks spawn at `depth = 0` with a fresh `chain_id`.** A hit with `depth = 0` is the only kind allowed to roll "on-hit" proc chances at full probability.
2. **Every derived proc inherits the *same* `chain_id` and `origin_id`, with `depth + 1`.** Same-chain procs stack on the ledger, so a target can never be hit twice by the same `chain_id` at the same depth with the same proc tag (kills "A procs B, B procs A" ping-pong cycles outright — the second occurrence is deduplicated by `(chain_id, depth, tag)`).
3. **`depth > MAX_CHAIN_DEPTH (4)` → the hit deals structural/positional effects only, zero damage and zero procs.** A 5th-hop mortar sapling still sprouts a tree (terraforming is *allowed* to chain further; *damage* is not), but it can never roll another proc.
4. **Self-closure:** if `source_id == target_id`, the proc is dropped (no self-perpetuating loops, e.g. recoil impulse → wall-slam on self → slam procs recoil).
5. **Two distinct chains (different `chain_id`) never decay each other.** Cross-chain interplay is the skill ceiling; intra-chain decay is the guardrail.

### 1.2 Decay & depth table — `d = 0.6`, `N = 4`

| Hop (depth) | Multiplier on entry-move damage/impulse/proc-chance | Cumulative output `Σ` (× base) | Cumulative proc chance (base `p` = 25% mortar-sprout, from `MORTAR_SAPLING_CHANCE`) |
| :---: | :---: | :---: | :---: |
| 0 (entry) | 1.00 | 1.00 | 25.0% |
| 1 | 0.60 | 1.60 | 15.0% |
| 2 | 0.36 | 1.96 | 9.0% |
| 3 | 0.216 | 1.176 → **1.976** | 5.4% |
| 4 (cap) | 0.1296 | **1.976 + 0.13 = 2.06 (analytic ceiling 2.0625…)** | 3.24% |

Closed form: `Σ_{i=0}^{4} 0.6^i = (1 − 0.6^5) / 0.4 = 2.0624`. Design budget consumed: **2.06×** on a *perfect* 5-link chain. Perfect chains require 4 consecutive conditional conversions (slow → shatter, shatter → bounce, bounce → slam, slam → sapling), each with human error ≥ 20%, so expected mastered output ≈ `2.06 × 0.8^4 ≈ 0.85×` above the two-link case (`1.6×`) — i.e. mastery is real but never degenerate.

**Why `0.6` and not Pillar 2's broader `0.5–0.7` band:** at `d = 0.5` the ceiling is `1.94×` (chains feel flat by hop 2 — hop 3 output `0.125×` is imperceptible); at `d = 0.7` the ceiling is `2.53×` and a lucky 3-link (`2.19×`) already exceeds the entire `d=0.6` budget. `0.6` centers the band so the *felt* experience (hops 1–2 do the work; hops 3–4 are gravy) matches the *math*.

### 1.3 Cycle prevention — the three killer loops and their kills

| Exploit loop (adversarial) | Why it can't run away |
| :--- | :--- |
| Mortar → sapling tree → GROVE aura overcharges turret → turret shot procs mortar | Turret shot is `depth ≥ 1`; its proc chance is `0.6^depth × 25%`; at depth 4 it's 3.24% and its damage is 13% — the loop's DPS converges geometrically, and `chain_id` dedup stops double-procs per target per depth. |
| Knockback A knocks B into wall-slam; slam re-knocks B into A's teammate | Re-knock inherits depth (+1). At depth 5 the impulse is positional only (movement tech, still fun) but deals no damage — "juggling" remains *expressive* (displacement scales) while damage converges. Displacement-only depth-5 hits also can't proc. |
| Cryo slow → shatter crit → AoE proc → re-slow (perma-lock) | Slow re-application checks `(chain_id, depth, "slow")` dedup *and* §2.3's slow-stacking rule (strongest slow wins, never additive). A target can be slowed by at most `1.5s + depth-scaled remainder` per chain, and §2.4's root immunity timer fires after any root. |

**Anti-farm rider:** chain damage against the *same* target is additionally subject to the per-target proc-suppression of §1.1 rule 2, so a stationary training dummy can never be a perpetual motion machine — a bot parking inside your engine gains you at most `2.06×` once per cooldown cycle, identical to the duelist who eats the full chain while trying to dodge. **Chain power must be dodge-tell-gated, not dummy-gated.**

### 1.4 Tuning table — proc-chain constants (new `config.rs` block)

```rust
pub const CHAIN_DECAY: f32            = 0.6;   // geometric multiplier per hop
pub const MAX_CHAIN_DEPTH: u8         = 4;     // hops past this are positional-only
pub const CHAIN_CEILING_ANALYTIC: f32 = 2.0625;// (1-0.6^5)/0.4 — assert target in tests
```

| Proc family (Loop 2 candidates) | Base trigger | Hop-1 effect @ 0.6× | Hard cap per chain |
| :--- | :--- | :--- | :--- |
| Seed Mortar sapling sprout (`MORTAR_SAPLING_CHANCE = 0.25`) | on mortar direct hit | 15% chance, 0.6× damage sapling-thorn | ≤ 3 trees per chain_id |
| Razor Dash wall-slam crit | knock into structure @ ≥ 240 u/s | 27 dmg (0.6 × 45 `RAZOR_DASH_DAMAGE`) | 1 crit per wall per chain |
| Cryo shatter (slow → hit) | target slowed + hit lands | 0.6× hit as bonus true damage | 1 shatter per slow instance |
| Titan Stomp sapling burst (`TITAN_STOMP_SAPLINGS = 3`) | stomp lands | depth-1 saplings, no damage | depth-1 only, never depth-2 procs |

---

## 2. Movement Soft-Caps & Trap Counter-Math

### 2.1 The velocity composition law

The single movement law from Pillar 1, stated exactly:

```text
v_total(t) = clamp_soft( v_move(t) + v_knock(t) )

clamp_soft(v) = C + (v − C) × S  for v > C      (soft cap; S = 0.25)
              = v                  for |v| ≤ C   (linear regime, uncapped feel)
              = −C − (|v| − C) × S for v < −C    (symmetric)
```

with:

| Constant | Value | Source / rationale |
| :--- | :--- | :--- |
| `C` (soft-cap onset) | `480.0` u/s | `SPRINT_SPEED (320) × 1.5` (`KNOCKBACK_FORCE_FACTOR` legacy). Walk 180 and sprint 320 live fully in the *linear* regime; only knock-surfing, dash-boost, and Grove-Glide tech ever taste the cap — the cap punishes speed-stacking, not baseline play. |
| `S` (soft-cap slope) | `0.25` | Above the cap, extra speed converts at 25%: to double your over-cap speed you must *quadruple* the impulse. Guarantees the next invariants. |
| `|v_total|` hard ceiling | `640.0` u/s | `C × (1 + S·k) → 640` asymptote; projectiles travel `900–1100` u/s, so even a maxed speed-demon is always out-runnable by aimed fire — hitscan-feel is preserved for defense. |
| `v_move` | `180` walk / `320` sprint (× aura bonuses, additive pre-cap) | existing `WALK_SPEED` / `SPRINT_SPEED`; Solar aura `+15%` adds *before* the cap check. |
| `v_knock` | impulse vector, `KNOCKBACK_DISTANCE / (KNOCKBACK_TICKS × DT)` = `96 u/s × 6 ticks` per application (≈ 1.5 tiles) | existing `combat.rs` impulse; additive to `v_move` (this is the "surf" — knockback no longer *overrides* momentum, it *adds*). |

**Per-tick integration (30 Hz, `DT = 1/30`):**

```text
v_knock(t+1) = v_knock(t) × F           (friction decay per tick)
F = 0.80  →  knock velocity halves every ≈ 3.1 ticks (69 ms); full decay ≈ 0.45s
v_move(t+1) = input vector (no inertia — snappy .io feel, prediction-friendly)
pos(t+1)   = pos(t) + v_total(t) × DT
```

`F = 0.80` is chosen so that a single knock impulse (96 u/s) travels `Σ 96×0.8^i × DT ≈ 16.0 units` ≈ 0.25 tiles of drift *beyond* the forced-shove window, matching the legacy 6-tick shove (`96 × 6 / 30 = 19.2 units` ≈ 0.3 tiles) within ±10% — old knockback feel is preserved exactly, but surf-stacking is now physically lawful instead of replaced.

### 2.2 Speed-stacking audit table (what the soft cap admits and denies)

| Movement stack | Raw sum | After `clamp_soft(480, 0.25)` | Time to cross 1 tile (64 u) |
| :--- | :--- | :--- | :--- |
| Walk | 180 | 180 | 0.36s |
| Sprint | 320 | 320 | 0.20s |
| Sprint + Solar aura (×1.15) | 368 | 368 | 0.17s |
| Dash (×3.0, 0.5s) | 960 | 480 + 480×0.25 = **600** | 0.107s |
| Sprint + double knock-surf (320+96+96) | 512 | 488 | 0.13s |
| Full engine: sprint + aura + dash + 2 knock + Glide-cancel | ~1400 | 640 (asymptote) | 0.10s |

**Reading:** the theoretical floor for crossing a tile is `0.10s` vs walk `0.36s` — a mastered player is **at most 3.6× faster than a walker**, never 8× (raw ratio 7.8×). The trap math in §2.3 is tuned so that *trap catch-radius scales with exactly this band*.

### 2.3 Trap counter-math — punishment scales with incoming speed

The inversion that makes Pillar 5's "invisible Vine Snares hard-counter reckless 480 u/s speed-demons" a *law* rather than a hope:

```text
trap_effect(v_in) keyed off the speed bin, not raw v:

  bin 0 (v_in < 200):  graze   → 0.6s slow (0.5×), no root
  bin 1 (200–320):     clip    → 1.0s slow (0.4×), no root
  bin 2 (320–480):     snare   → 1.2s root + 0.6s slow (0.5×)
  bin 3 (> 480):       shatter → 1.8s root + cryo-shatter window (§1.3 row 3)
```

**Why bins, not a line:** `root_dur = k × v_in` is exploitable at the margins (players throttle to 479 u/s and ignore traps entirely). Binned thresholds create *honest tells* (the Snare's pre-arm shimmer is visible for 0.4s; a bin-3 player committed past the arm time cannot brake from 480→319 in `< 0.4s` because friction `F=0.8` only removes 20%/tick — braking 480→320 takes `ln(1.5)/ln(1.25) ≈ 2.3 ticks = 77ms`... *from full release*; but trap arm is 0.4s ahead and human reaction is 0.25s, so the *tell* wins only for the *watchful*, which is the skill we're selling).

**The shatter-payoff identity (design invariant):**

```text
For any v_in > 480:  distance lost to root (1.8s × v_in) ≥ 864 units ≈ 13.5 tiles
```

A speed-demon who eats one bin-3 snare loses more ground than their entire engine gained over the previous 5 seconds (640 u/s × over-cap premium ≈ 160 u/s × 5s = 800 u < 864 u). **Traps mathematically out-value maxed speed-stacking.** That is the whole Pillar-5 promise in one inequality.

Cryo-Nets (BioEngineer EMP Vine-Net) use the same bins with the class-flavored twist: root duration is `1.0s / 1.4s / 2.0s` for bins 1/2/3, and the net's *thrown* speed (900 u/s) means it always outruns the target's ≤ 640 u/s — but the net's radius is small (1 tile), so the dodge is *lateral*, rewarding prediction over raw speed.

### 2.4 Anti-frustration riders on all roots/slows

1. **Root immunity timer:** after any root ≥ 1.0s expires, the target is root-immune for `1.5×` the root duration (min 1.5s). No perma-chain CC even between two different players' traps — the second trap's root is downgraded to a bin-lower slow.
2. **Dash breaks slows into bursts** (existing Pillar 1): activating any dash *while slowed* converts remaining slow duration into `+30%` speed for the residual seconds — being caught is a *tempo moment*, not a death sentence.
3. **Damage-while-rooted discount:** hits landed on a rooted target within the root's first 0.5s deal full damage; after 0.5s, damage to the rooted target is `0.6×` (the *ambush* is rewarded; the *execution of a helpless victim* decays, keeping TTK floor honest — see §4.3).

---

## 3. Anti-Snowball & Anti-Stalemate Valves

### 3.1 Structure biomass upkeep — abandoned mega-bases dissolve

Territory is defined by *active presence*: a structure is **upkept** while its owner (or owner's ally-turret aura) is within `TERRITORY_RADIUS = 12 tiles`, else it is **fading**.

```text
upkeep_biomass(structure) per second, while fading:
    f_hp = current_hp / max_hp                      (0..1)
    decay = 1 + 4 × (1 − f_hp)                       HP/s lost, quadratic-in- feel
    biomass debt = decay × 0.25                      drawn from owner if online, else accrues

When biomass debt accrues (owner offline / broke) for > 20s:
    decay doubles (bases don't linger as free walls)

Half-life targets:
    Vine Wall  (450 HP):  full-HP abandoned  → 50% in ≈ 5.2 min   (nuisance, not wall)
    Turret     (350 HP):  damaged (50%)      → 50% in ≈ 2.5 min   (raided bases scar fast)
    Shrine     (850 HP):  see §3.2 pulse; upkeep decay × 0.5 (shrines decay slower but pulse)
```

**Why a half-life and not a flat timer:** flat "abandoned for 60s → delete" punishes roaming playstyles (the *fun* part) with cliff-edge loss. Exponential decay lets a raider chip a fading base for value, lets a returning owner save it (upkeep instantly restores decay to 0), and mathematically guarantees an untouched abandoned mega-base is below 10% HP in `log(0.1)/log(1 − ~avg decay/HP) < 15 min` — **no structure survives a match it didn't defend.**

Anti-frustration guard: decay never fires within the first `30s` after placement (no "I walked 5 tiles to chop and my wall evaporated") and *never* on Saplings/Young trees (trees are the carbon economy, not fortifications; they already have natural stage rules).

### 3.2 Golden Eco-Shrine Vulnerability Pulse — `10s` every `90s`

The turtling leader's shrine (`850 HP`, `SHRINE_CREDITS_PER_SEC = 2.0`, the strongest passive in the game) becomes **raidable by law**:

```text
pulse cycle:  80s shielded (armor ×3) → 10s VULNERABLE (armor ×1, +50% damage taken)
              countdown telegraphed to ALL players 5s ahead (visible "raid window" HUD badge)
```

| Scenario (attacker DPS on shrine) | Shielded phase (×3 armor) | Vulnerable pulse (×1 armor, +50% dmg) |
| :--- | :--- | :--- |
| Single raider, ~50 DPS | ~51s to kill — impossible in window | 850 / 75 ≈ **11.3s — nearly one full pulse** |
| Two-player raid, ~110 DPS | ~23s | 850 / 165 ≈ **5.2s — one comfortable pulse** |
| Full engine chain (2.06× budget ≈ 150 DPS) | ~17s | **3.8s — one pulse with margin** |

**Design intent encoded in the numbers:** a *solo* raider cannot one-pulse a full-HP shrine (needs 2 pulses minimum → gives defender 90s to react to the first pulse's damage), a *duo* one-pulses it, and a mastered *engine* one-pulses it with time to spare. Turtle value is real (2 credits/s = 180 credits/pulse-cycle shielded) but every 90s the leader must *show up* — the HUD telegraph means "I was AFK-farming while leading" is a strategic choice with a known, announced bill.

Anti-frustration rider: the pulse is announced 5s early to *both* sides; defenders inside 12 tiles get a `+15%` repair aura during the pulse (defense has home-field advantage, but only with bodies present — reinforcing §3.1's "territory = presence").

### 3.3 Carbon Inertia Escalation — Koschei's Guild drills deeper

Stalemate detector (evaluated every 5s, hysteresis `±0.15`):

```text
stalemate(t) := global_temperature ≤ 16.0°C   (Cool/Gaia band held)
             for a continuous STALEMATE_GRACE = 90s
```

While stalemate holds past grace, the Lumberjack director's base emission injection escalates:

```text
drill_bonus(t) = 0.5 + 0.5 × floor(elapsed_stalemate / 60s)   [Carbon/s]
```

| Continuous stalemate duration | Extra base emissions | Time to next climate threshold (from 16.0°C, α = 0.04 temp-lag) |
| :--- | :--- | :--- |
| 0–90s (grace) | 0 | — (peaceful eco-farm window, by design) |
| 90s–150s | +0.5/s | ≈ 150s to Smog band |
| 150s–210s | +1.0/s | ≈ 75s |
| 210s+ | +1.5/s, +0.5/s per further minute | boss waves on calendar compression; Acid Rain corrosion hits the turtlers' own walls (§3.1 decays *faster* under Acid Rain — stacking valves, not competing ones) |

**Why grace = 90s:** it equals exactly one Shrine pulse cycle (§3.2) — a leader gets *one* full defensive decision-cycle of peaceful farming before the world starts asking questions. Both valves share the same clock so the raid pressure and the climate pressure arrive *together*, forcing the endgame rather than dribbling it.

Escalation resets (fully, to `0.5/s` baseline behavior) the moment temperature exits the Cool band, with the same hysteresis — no thrash. The escalation is *global and announced* (Koschei's drill visual on the world map): it's a pressure valve with a visible villain, not a silent difficulty knob.

### 3.4 Underdog Comeback Math

Median gate (evaluated every 10s, over living players):

```text
underdog_i := (xp_i < median_xp) OR (credits_i < median_credits)

If underdog_i:
    carbon_credit_gain ×= 1.35            (+35%)
    sapling_cost = 1 wood                 (from 2; ª see §4.1)
    sapling_growth ×= 0.85                (underdog growth spurt, 5.1s vs 6.0)
Else: full price.
```

**Bracket audit (24-player lobby, medians as the knife):**

| Player state | Credit income vs leader | Effective wood-per-minute (chopping own planted Young trees @ 6 wood yield, 2-wood cost) |
| :--- | :--- | :--- |
| Leader (above both medians) | 1.00× | 2 × (6 − 2)/cycle-net → net +4 wood per 6s own-tree cycle ≈ 40 wood/min |
| Underdog (below both) | **1.35×** | cost 1 → net +5 per cycle + 0.85 growth → ≈ **59 wood/min** (+47% tempo) |
| Ping-pong player (alternates) | gated per-check (10s), no banking | smoothing prevents flip-farm exploits |

**Why 35% and not 50%:** the pip curve (`TechBranch::pip_cost`: 40/80/140, total 780 for a full branch) means +35% credit gain closes the *pacing* gap (a full GROVE branch in 100s of underdog time vs 135s of leader time) without closing the *power* gap — the leader keeps their pips; the underdog keeps a plausible clock. Larger multipliers create "intentional losing" strategies (the classic .io degenerate loop); 1.35× never makes losing better than winning, only *recoverable*.

**Hard rule:** underdog status grants **zero combat stats**. Comeback is tempo (resources/time), never stat-check — a behind player who wins a fight wins it by out-playing, not by hidden damage buffs. This is the anti-frustration mirror of §2.3: punishment scales with *recklessness*, help scales with *tempo*, neither touches the hit-math.

---

## 4. TTK & Economy Pacing Targets

### 4.1 Starting resources & early game — from abundance to choice

Current: `HUMAN_START_WOOD = 120, HUMAN_START_BIOMASS = 40` (config.rs:63). Target:

| Resource | Current | **Target** | Why this exact number |
| :--- | :--- | :--- | :--- |
| Start Wood | 120 | **40** | Exactly one Police Station (50, rounded down to affordable after 1 chop) *or* two turrets-plus-wall *or* a 20-sapling grove. 40 admits ~3 meaningfully different opening builds; 120 admits all of them simultaneously (Diagnosis §1.5). |
| Start Biomass | 40 | **20** | One Solar Panel (25→ affordable after one overgrowth harvest at 15 biomass, `OVERGROWTH_BIOMASS_YIELD`) or two walls' biomass — not both. Sprint costs 4/s, so biomass is also the *movement* budget: opening sprint is a real trade. |

Sapling cost stays at `2` wood for on-par players (a 40-wood opener = 20 saplings is a legitimate *all-in economy* build; the underdog price of 1 per §3.4 never applies at match start — the median gate needs 10s + non-trivial spread before it first evaluates, and we additionally suppress underdog pricing for the first 30s).

**Opening decision table (t = 0–45s):**

| Build order | Cost from 40/20 | Power spike | Vulnerable window |
| :--- | :--- | :--- | :--- |
| Rush Turret (70 wood) | 30 wood short → ~9 sapling-free wild chops @ ~12/s gather | area denial @ ~75s | 0–75s, no walls, no sprint reserve |
| Rush Station (50 wood) | 10 short → 2 chops | officer body @ ~20s | officer is 100 HP bait vs first Brute @ 2:00 |
| 20-Sapling grove | 40/0 | Young-tree chop income @ 6s → 5s (3.5s GROVE-p1 later) | 0–6s of pure planting; Raider bots read groves as beacons |
| Solar + walls (25+10 wood, 10+4×2 bio) | 40/18 | Ley-line speed, 2 chokes | near-zero offense; map presence only |

Each row spikes at a different timestamp — **the 40-wood opener is a rock-paper-scissors clock**, which is what "early choices matter" means operationally.

### 4.2 Sapling & harvest pacing

| Stage | Grow time | Chop yield (wood/bio) | Chops to fell (`tree_dmg = max(3×melee, 55)`; Sproutling melee 40 → 120) | Net wood/min, self-planted loop |
| :--- | :--- | :--- | :--- | :--- |
| Sapling | 6.0s (3.5s GROVE p1) | 2 / 0 | 1 | (2−2)/6s = 0 (lossless probe) |
| Young | → 14.0s age | 6 / 1 | 2 (160/120 → 2) | (6−2)/14s ≈ 17/min |
| Mature | 14s+ | 12 / 4 | 3 (250/120 → 3) | (12−2)/14s ≈ 43/min |
| Ancient | — | 35 / 12 | 9 | endgame engine |

Pacing targets (asserted in the headless arena test):
- Wood-per-minute at minute 2 (pure PvE opener): **≥ 35** (from 0 passive income — matches Diagnosis "no passive income" fix while keeping the 6s loop).
- Wild-tree contest: 750 trees / 24 players, but *Young+* trees cluster in 6 hotzones → a player leaving their zone travels `≥ 15 tiles ≈ 5.4s at walk` to contest. **The 6.0s sapling wait and the 5.4s travel time are the same number on purpose** — planting at home vs roving for richer wild trees is time-neutral, so the choice is *risk* (encounters) not *clock*.

### 4.3 PvP TTK targets

Definition: time from first damage application to death, given class-tier parity, no healing, both players acting.

| Duel shape | Target TTK | Math (Tier-1 Sproutling vs Sproutling, 100 HP, melee 40 @ 0.5s) |
| :--- | :--- | :--- |
| Even duel, both mashing melee | **3.0–5.5s** | 100/40 = 3 clean hits = **1.5s bare** → too fast; TTK floor guard: melee-vs-melee PvP damage `×0.7` (28/hit → 4 hits = **2.0s + whiff/kite real-time ≈ 3.0–4.0s**). The 0.7 multiplier applies *only* to sprout-vs-sprout melee, never PvE. |
| Even duel, full combo-chain punish (slow → shatter → slam → 2 hits) | **1.5s minimum, hard floor** | Chain budget 2.06× ≈ 82 burst + 28×2 follow-up = 138 > 100 HP → one-punch. Floor guard: any single chain's total damage to one target is capped at **85% of target max HP** (`CHAIN_BURST_CAP_FRAC = 0.85`); follow-up hits after 0.5s of rooted helplessness are 0.6× (§2.4.3). No death inside 1.5s without three separate player-authored decisions landing. |
| Tier mismatch (Gaia Titan 380 HP vs Sproutling 40 dmg) | 9.5s bare / ~5s realistic | Tier mismatch is *supposed* to be survivable-but-doomed; the Sproutling's escape tools (dash, §2.4.2) are the intended answer, not the HP bar. |
| Turret focus (Eco-Turret 25 dmg @ 0.8s interval) on Sproutling | 3.2s solo / structure arcs | Structures add pressure, never solo-kill a moving player: turret projectile speed 1100 vs player ≤ 640 → dodgeable at range; turret accuracy is aim-locked pre-shot with 0.25s visible charge tell. |

**Why `3.0–5.5s` even-duel and `1.5s` combo floor:** at 30 TPS with 180–320 u/s movement and 0.5s melee cooldown, 3.0s is ~6 swing windows — enough for 2 dodges, 1 counter-trade and a dash; 5.5s admits full ability rotations (cooldowns 6–15s mean *one* ability per short duel — abilities are openers/enders, not spammable). The 1.5s combo floor exists so that death always contains at least one *recognizable mistake* (ate the slow, ignored the tell, stood in the trap bin) — instant death with no counterplay is the #1 anti-frustration violation in .io postmortems.

### 4.4 Economy pacing summary table (per-minute targets, minute index)

| Minute | Median wood/min | Median credits/min (shrines/solar/sequestration/Gaia stack) | Expected level (xp curve `120·n^1.65`) | Climate state |
| :--- | :--- | :--- | :--- | :--- |
| 1 | 35 | 15 (solar 0.5/s × few) | 2–3 | pristine |
| 3 | 55 | 60 (first structures) | 5 (first evolution gate) | first event window |
| 6 | 70 | 140 (one pip bought: 40) | 8–10 (second gate) | Cool/Gaia stalemate clock likely armed (§3.3) |
| 10 | 80 | 260 (GROVE 2 / LAW 1-2) | 12–15 (third gate) | escalation forcing boss cadence |
| 15 (endgame) | 90 | 400+ (full branch 780 contested) | 15–20 | Acid/Catastrophe pressure; shrine pulses decide leader |

Anti-frustration riders across the whole economy:
- **No death spiral:** death drops tempo/loot (relics, §Pillar-4; carried wood capped at `30%`), *never* pips or level — respawning behind is comeback-math (§3.4) territory, not deletion.
- **Hard spend floor:** pip costs 40/80/140 never scale with match time — pricing is positional, not inflationary, so a player who understands the clock can always plan exact purchase timestamps.
- **Every strong passive has a bill:** shrine → pulse (§3.2); mega-structures → upkeep (§3.1); speed engines → traps (§2.3); eco-turtling → drills (§3.3). **Nothing in the game is free forever.** That single sentence is the Pillar-5 acceptance test.

---

## 5. Acceptance asserts (to be ported into `crates/sim/src/tests.rs` in Loop 2)

1. `chain_budget`: a scripted 5-link perfect chain deals `≤ 2.0625 ×` entry damage and `≤ 0.85 ×` target max HP to any single target.
2. `soft_cap`: for randomized impulse stacks, `|v_total| ≤ 640.1` and `d(v)/d(raw) ≤ 0.25 + ε` above `C`.
3. `friction`: knock impulse decays within `0.5s` to `< 5%`; total drift per single impulse within ±10% of legacy 19.2 units.
4. `trap_bins`: for each bin, scripted entry speeds produce exactly the table's root/slow durations; root-immunity timer blocks re-root.
5. `upkeep_half_life`: an abandoned full-HP wall reaches `≤ 50%` in `300±20s`; a defended one never decays; no decay within first 30s.
6. `pulse_math`: solo 50-DPS attacker cannot take a full-HP shrine below `50%` in one 10s pulse; duo 110-DPS can.
7. `escalation`: temperature held ≤ 16.0°C for 200s produces drill emissions `= 0.5 + 0.5×floor(110/60) = 1.0/s`.
8. `comeback_bounds`: underdog credit multiplier ∈ `[1.0, 1.35]`; no combat stat differs by underdog state.
9. `ttk_floor`: scripted full combo-chain on a rooted target cannot kill before 1.5s; even-duel melee TTK ≥ 3.0s.
10. `start_resources`: human spawn = 40/20 exactly; first 30s apply no underdog pricing.

---

*Scratch status: math pinned against live constants (`config.rs` 2025 audit). Fold sections 1–4 into `02-CHAIN-MECHANICS-AND-MASTERY.md` as its "Balance Guardrails" chapter; section 5 becomes test tickets.*
