# 02 — Chain Mechanics & Mastery: Kinetic Law, Legal Exploits, and the Secretly Competitive Layer

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 2 Synthesis (Movement/Combat Tech + Chainable "Legal Exploits" + Competitive Layer + Balance Math)
**Status:** **Authoritative specification.** Supersedes and folds the four Loop 2 scratch documents (`_scratch/loop2_kinetic_combat.md`, `_scratch/loop2_chain_engines.md`, `_scratch/loop2_competitive_mastery.md`, `_scratch/loop2_balance_math.md`). Where those drafts disagreed, this document is the single source of truth.
**Inputs:** `01-DIAGNOSIS-AND-PILLARS.md` (all 5 Pillars), `crates/sim/src/{combat.rs, step.rs, entities.rs, config.rs, economy.rs, climate.rs}`, `crates/protocol/src/lib.rs`
**Feeds:** Loop 3 (`03-COLLECTIBLES-AND-ASSETS.md`), Loop 5 (`00-MASTER-SPEC.md`, `05-INTEGRATION-AND-RUBRIC.md`)

**Simulation facts used throughout:** 30 TPS (`DT = 1/30 s`), tile = `64.0 u`, walk `180 u/s`, sprint `320 u/s`, dash `540 u/s` over 10 ticks, melee cooldown `0.5 s`, projectile speeds `900–1100 u/s`. **Supplemental (as-built):** the Secondary Power projectiles travel on the same projectile pipe — `ProjectileKind::{ThornLance, ArcBolt, GaleChakram}` — and the boss-faction specialists add `ScorchBolt` (Pyro-Sawyer) and `BossSawblade` (spinning barrage saw) kinds (`crates/protocol` `ProjectileKind`).

**Reconciliation decisions (binding, applied everywhere below):**

| Topic | Scratch values | **Unified value** |
| :--- | :--- | :--- |
| Momentum friction | `0.78` (kinetic) vs `0.80` (balance) | **`MOMENTUM_FRICTION = 0.78` per tick** on the additive momentum channel. Legacy knockback feel is preserved within ±10% drift tolerance (§1.2). |
| Speed cap | hard clip at `480` (kinetic) vs soft cap `C=480, S=0.25`, asymptote `640` (balance) | **Both, layered:** momentum channel hard-capped at `480 u/s`; *composed* speed (input + momentum) passes a soft cap `C = 480`, slope `S = 0.25`, asymptote `640 u/s` (§1.2). |
| Chain decay | `δ ∈ [0.5, 0.7]` per-chain (chain engines) vs `d = 0.6` (balance) | **One law for all chains: `δ = 0.6` per hop, `MAX_CHAIN_DEPTH = 4`, analytic ceiling `2.0625×`** (§3.1). Per-chain δ variance (0.5/0.55/0.65) is eliminated. *Time*-based decays (loot rot, bounty fade, egg value) are not chain hops and keep their own constants (§5.7). |
| Trap law | snare triggers at `≥ 260 u/s` with fixed 1.5 s root (kinetic) vs speed bins from 200 (balance) | **Binned trap law with trigger floor 260:** `< 260` no trigger; `260–320` clip; `320–480` snare; `> 480` shatter (§1.7). |
| Dash-broken slow bonus | `+25%` (kinetic) vs `+30%` (balance) | **`+25%` of SPRINT_SPEED** (§1.6). |
| Death drops | 40% wood (competitive) vs 30% cap (balance) vs 20% (chain 8) | **30% of carried Wood/Biomass, 30% of carried Carbon Credits, active Relic always** (§4.3). |
| Domino telegraph | 3-tick tell (kinetic) vs 1.2 s (chain engines) | **36-tick (1.2 s) fall-line telegraph**, then 9-tick crush resolution (§2.4). |
| Sprint energy drain | 12/s (kinetic, "current constants") vs 4/s (balance) | **`12 Energy/s` drain, `3 Energy/s` regen** (unchanged current constants). |

---

## 0. Hard Invariants (the constitution of this spec)

| # | Invariant | Rationale |
| :--- | :--- | :--- |
| G1 | **One momentum law for everything.** Knockback, dash, recoil, and wind are instances of a single additive impulse channel with friction decay. | Pillar 1 "Physics Lawyer": tech must be *learnable as physics*, not memorized as exceptions. |
| G2 | **Determinism preserved.** All windows are integer tick counts. No wall-clock, no client authority. `crates/sim` is the only authority. | Hard Gate 2 golden determinism test. |
| G3 | **Every tech has a visible tell and a lethal counter.** | Pillar 5 "Anti-Snowball & Counter-Knowledge". |
| G4 | **Soft-capped speed.** Momentum ≤ `480 u/s`; composed speed soft-capped (`S = 0.25`, asymptote `640 u/s`). Dash is the only state that writes `540` (i-frame-gated, unsteerable, unextendable). | Prevents degenerate uncapped surf/kite loops; `480` is reachable only via skilled input. |
| G5 | **Bounded chaining.** Every chain hop applies `δ = 0.6`; chains terminate at depth 4; self-feeding loops apply an extra `δ_env = 0.85` per cycle. No infinite engines. | Pillar 2 "bounded by geometric decay, never infinite". |
| G6 | **No pay-to-move, no pay-to-win.** Every constant here is in-match skill/economy. Ratings and badges derive only from in-match telemetry. | DESIGN.md anti-P2W stance. |
| G7 | **Casual invisibility.** A player under 5 hours never sees the mastery HUD; competitive systems render nothing below rank B. | Pillar 4 / competitive layer. |
| G8 | **Power is loud.** Any output above 150% of the base system's value paints the actor on the Bounty Board and emits an aggro ping. | Pillar 5. |

---

## 1. Unified Momentum Law & the 5-Layer Movement Stack ("Sprout Flow")

### 1.1 What is being replaced

Current legacy behavior: `apply_knockback` (combat.rs) writes a single `Knockback { vx, vy }` that *overwrites* any prior impulse, applied as a fixed displacement share over 6 ticks; a new knockback replaces a dash in flight and vice versa. Knockback is displacement-driven, not velocity-driven; there is no friction, no addition, no surfing. This is the "organ with no circulatory system" from the Diagnosis.

### 1.2 The Law

Replace the Sprout body's single `Option<Knockback>` with an additive momentum vector, resolved once per tick in `step.rs` movement resolution:

```text
Momentum state (per Sprout):
  vel: (f32, f32)          // additive momentum velocity, u/s
  impulse_events: u32      // distinct impulse grants in the last 90 ticks (3 s) — Flow meter

Per tick (dt = 1/30):
  1. vel = vel × MOMENTUM_FRICTION (0.78) + Σ impulses_granted_this_tick
     (impulses born from the player's own chain carry IMPULSE_CHAIN_DECAY = 0.6 per prior hop)
  2. if holding input opposing vel: vel ×= MOMENTUM_INPUT_BRAKE (0.85)   // extra bleed
  3. if |vel| > MOMENTUM_SOFT_CAP (480): vel = normalize(vel) × 480      // channel hard cap
  4. v_raw  = v_move + vel                // input and momentum are ADDITIVE, independent channels
  5. v_total = clamp_soft(v_raw)          // composition soft cap
  6. pos += v_total × dt

clamp_soft(v):   |v| ≤ 480            → v
                 |v| > 480            → sign(v) × (480 + (|v| − 480) × 0.25)   // asymptote 640
```

**Constants (new, `crates/sim/src/config.rs`):**

| Constant | Value | Meaning |
| :--- | :--- | :--- |
| `MOMENTUM_FRICTION` | `0.78` / tick | Velocity retained each tick. Half-life ≈ 2.8 ticks (~93 ms). An impulse of `V` covers `≈ V × dt / (1 − 0.78) ≈ 4.5·V/30` u total; a `480 u/s` impulse travels ≈ `72 u` (1.1 tiles). Single-impulse drift lands within ±10% of the legacy 6-tick shove (19.2 u). |
| `MOMENTUM_SOFT_CAP` | `480.0` u/s | Hard cap on the momentum channel (G4). Walk 180 / sprint 320 live entirely below it. |
| `SOFT_CAP_ONSET / SLOPE` | `480.0 / 0.25` | Composed speed soft cap: above `C`, extra speed converts at 25% — doubling over-cap speed requires quadrupling the impulse. |
| `SPEED_ASYMPTOTE` | `640.0` u/s | `C × (1 + S·k)` limit. Projectiles travel `900–1100 u/s`, so even a maxed speed-demon is always out-runnable by aimed fire. |
| `MOMENTUM_INPUT_BRAKE` | `0.85` / tick while moving *against* momentum | Bleeds momentum 2.3× faster than friction alone: skilled players land precisely; panicked players slide. |
| `IMPULSE_CHAIN_DECAY` | `0.6` | Momentum granted *from a source the player's own momentum created* (wall-slam ricochet, Domino push-back) is scaled `0.6` per prior chain hop (G5, same law as §3.1). |

**Impulse sources and magnitudes (u/s granted to the additive channel):**

| Source | Impulse | Direction | Tell |
| :--- | :--- | :--- | :--- |
| Police laser / turret bullet hit | `330` | away from attacker | instant |
| Spike wall contact | `240` | away from wall normal | instant |
| Boss slam (Bulldozer Mech / Mega-Lumberjack) | `420` | radial from impact | 6-tick windup telegraph |
| Melee hit (any faction) | `180` | away from attacker | instant |
| Razor Dash (`Space`) | `540` | input direction, 10 ticks, i-frames | dash state |
| Seed Mortar fire | `60` recoil | opposite of aim | instant |
| Seed Dart fire | `25` recoil | opposite of aim | instant |
| Wall-Slam ricochet (you hit a wall) | `0.6 ×` incoming | reflected | instant |

**Key semantic change:** knockback and dash no longer *cancel* each other. Dash i-frames still negate incoming *damage*, but the impulse lands on the momentum channel the instant dash ends (if within its 6-tick grant window). This single change creates the Layer-3 tech tree.

**Speed-stack audit (what the law admits and denies):**

| Movement stack | Raw sum | After `clamp_soft(480, 0.25)` | Time to cross 1 tile (64 u) |
| :--- | :--- | :--- | :--- |
| Walk | 180 | 180 | 0.36 s |
| Sprint | 320 | 320 | 0.20 s |
| Sprint + Solar aura (×1.15) | 368 | 368 | 0.17 s |
| Dash (`vel = 540`) + sprint | 860 | 480 + 380×0.25 = **575** | 0.11 s |
| Sprint + surfed laser impulse (`320 + 412`) | 732 | **543** | 0.12 s |
| Full engine (aura sprint + 480 momentum) | ~848 | **~572 → 640 asymptote** | 0.10 s |

Reading: the theoretical floor for crossing a tile is `0.10 s` vs walk `0.36 s` — a mastered player is at most **~3.6× faster than a walker**, never 8× (raw ratio ~7.8×). Trap math (§1.7) is tuned so catch-power scales with exactly this band.

### 1.3 Layer 1 — Walk / Sprint (baseline)

Walk `180 u/s`, Sprint `320 u/s`, `12 Energy/s` drain, `3 Energy/s` regen (current constants, unchanged). Sprint is input-only; momentum channel at zero. **Counter:** trivial — any slow.

### 1.4 Layer 2 — Grove-Glide (plant-cancel momentum)

**Problem fixed:** planting a Sapling (Slot 1, `2` wood) currently forces standing still; masters should lay "tree highways" at full sprint.

- **Input buffer:** the plant action queues a **6-tick (200 ms) buffer**. Pressing `1` while sprinting executes the plant when legal (resource check, tile free) *without zeroing velocity* — planting applies **no momentum penalty** if the buffer resolves within the 6 frames.
- Resolving *outside* the buffer (player stops to plant): legacy behavior — a 1-tick `50%` input cut (subtle "heaviness").
- **Grove-Glide streak:** consecutive buffered plants keep a hidden streak counter; at streak ≥ 3, each buffered plant grants `+30 u/s` for 6 ticks (faint speed ribbon tree-to-tree). A master laying 6 trees in a lane travels at ~`350` effective instead of stutter-planting at ~`250` average. The `+30` impulse is chain-class (`0.6`-decay): it never stacks with itself and is consumed (zeroed) by any knockback received.
- **Counter-tell & tax:** buffered plants still cost `2` wood and emit the plant sound; a sprint-planter is audible and visible (dirt-kick particles); their highway is flammable/climate-coupled. An enemy Cryo-Net on the lane converts the highway into a slow corridor.

### 1.5 Layer 3 — Knock-Surf & Recoil-Glide

#### 1.5.1 Tech: Knock-Surfing

**Definition:** converting an incoming hostile impulse into personal burst speed by aligning your own input with it.

1. Hostile impulse lands (e.g. Police laser: `330 u/s` away from the shooter).
2. If the player's input direction is within **±60°** of the impulse direction **on the tick the impulse is granted** (`surf_window = 1 tick` = 33 ms), the impulse becomes a **Surf**: boosted to `×1.25` and its friction decay halved for the tail (effective `0.89`, ~9-tick / 300 ms).
3. Stacking Sprint on top: raw `320 + 412 = 732` → soft-capped to `543 u/s` (§1.2). Advertised experience: "burst above 320, momentum never past 480, composed speed never past 640."
4. Dashing into the surf tail (`Space` during the 300 ms window) replaces `vel` with the dash's `540` (i-frames intact) and **refunds 10 Energy** on perfect surf timing — the risk/reward for deliberately eating a laser.

**Surf-grant table:**

| Incoming impulse | Surf-boosted | Raw with aligned sprint | Duration (0.89 decay) |
| :--- | :--- | :--- | :--- |
| Melee `180` | `225` | `545` → soft-capped `~496` | 9 ticks (300 ms) |
| Spike wall `240` | `300` | `620` → soft-capped `~525` | 9 ticks |
| Police laser `330` | `412` | `732` → `543` | 9 ticks |
| Boss slam `420` | `480` (channel cap) | `800` → `560` | 9 ticks |

**Tell:** surfed players emit a green streak line along `vel`. The 1-tick window equals the laser's flight time minus lead — the shooter sees a stationary sprinter facing away and can bait a surf by faking the shot (police laser has a 4-tick charge glow).

**Energy:** surfing costs no Energy. It costs *positioning*: you accept the enemy's chosen knock direction.

#### 1.5.2 Tech: Mortar Recoil-Gliding

**Definition:** weapon recoil as self-propulsion — rocket-jumping for gardeners.

- Seed Mortar fire: `60 u/s` recoil; Seed Dart fire: `25 u/s` (opposite aim). Alone at rest this is cosmetic (~9 u of travel).
- **Recoil-Glide rule:** while `|vel| ≥ 200 u/s`, each recoil impulse is doubled (`120` mortar / `50` dart) and granted with friction `0.90` for that tick. G5-safe: it cannot *start* an engine from standstill, only *sustain* momentum created by dash/surf.
- **Rocket-Gap:** firing the mortar *during a dash's 10-tick grant window* at a downward angle converts up to `0.35 × 540 = 189 u/s` of dash impulse into post-dash horizontal glide (≈6-tick friction tail, ≈ `28 u` extra range). Combined with a surf this crosses ~3.5 tiles of gap — a Spike-wall choke, never a base wall line.
- Recoil into your own Vine/Spike wall self-stings (`20` thorn damage + `0.35` slow) — a real cost.
- **Cooldown interlock:** mortar `RANGED_COOLDOWN = 0.4 s` (12 ticks) rate-limits the glide: steady-state extra speed ≈ `+95 u/s` — recoil-glide raises effective travel from `320` to ~`415`, always under the cap, always audible (mortar thump + player-only wind-loop at `> 380 u/s`).
- **Counter-tell:** 16-tile mortar range and loud report make gliders trivially locatable; Cryo-Nets (§1.8) tax sustained `> 380 u/s` travel.

### 1.6 Layer 4 — Thorn-Skip / Dash-Break (slow conversion)

**Definition:** dashing *out of* a Cryo/Thorn slow converts the slow's remaining duration into a burst.

- Dash (`Space`) beginning while `statuses.slowed > 0`: the slow is **cleared and consumed**, granting `vel += 25% × SPRINT_SPEED × (remaining_slow / max_slow)` — on a fresh full Cryo slow (`1.5 s`, `0.40`), that is `0.25 × 320 × 1.0 = 80 u/s` — plus the dash's own `540`, held as an **18-tick (0.6 s) momentum tail** with friction `0.90` after the i-frames end.
- The conversion **consumes** the slow (it cannot be re-broken); dash costs `25` Energy as usual. Thorn-Skip is strictly an *answer*, not a generator: self-inflicted slows (recoil into own vine) convert at `0.5×`.
- **Counter-tell:** the dash-break emits a white-blue "shatter-streak" — the Cryo shooter instantly knows the target is slow-immune and should switch targets or drop a Snare (Layer 4 cannot break *roots*).

### 1.7 The Binned Trap Law (movement's hard counter)

Punishment scales with *incoming speed*, binned, with the trigger floor at the Flow speed floor:

```text
trap_effect(v_in) keyed off the speed bin, measured at the trigger tick:

  v_in < 260 u/s:   PASS   — no trigger (walkers and light joggers pass safely over snares)
  bin 1 (260–320):  CLIP   — 1.0 s slow (0.4×), no root
  bin 2 (320–480):  SNARE  — 1.2 s root + 0.6 s slow (0.5×) + full momentum zeroing
  bin 3 (> 480):    SHATTER— 1.8 s root + cryo-shatter window + full momentum zeroing
```

**Why bins, not a line:** `root_dur = k × v_in` is exploitable at the margins (players throttle to 479 u/s and ignore traps). Binned thresholds create honest tells — the Snare's pre-arm shimmer is visible for 0.4 s (12-tick arm); a bin-3 player committed past the arm time cannot brake from 480→319 within it (friction removes only 22%/tick; braking 480→320 takes ~2.3 ticks from full release, but trap arm is 0.4 s ahead and human reaction is 0.25 s — the tell wins only for the *watchful*, which is the skill being sold).

**The shatter-payoff identity (design invariant):**

```text
For any v_in > 480:  distance lost to root (1.8 s × v_in) ≥ 864 u ≈ 13.5 tiles
```

A speed-demon who eats one bin-3 snare loses more ground than their entire engine gained over the previous 5 seconds (640 u/s over-cap premium ≈ 160 u/s × 5 s = 800 u < 864 u). **Traps mathematically out-value maxed speed-stacking.** That is Pillar 5's promise in one inequality.

**Anti-frustration riders on all roots/slows:**

1. **Root immunity timer:** after any root ≥ 1.0 s expires, the target is root-immune for `1.5×` the root duration (min 1.5 s). A second trap's root is downgraded to a bin-lower slow. No perma-chain CC even across two players' traps.
2. **Dash breaks slows into bursts** (§1.6) — being caught is a tempo moment, not a death sentence.
3. **Damage-while-rooted discount:** hits on a rooted target deal full damage within the first 0.5 s; after 0.5 s, damage is `0.6×`. The *ambush* is rewarded; executing a helpless victim decays (TTK floor, §5.4).

### 1.8 The two named traps

#### 1.8.1 Vine Snares (invisible to enemies)

- **Placement:** LAW pip-2 ability / police-drone deployable, on an **empty tile**; arms after **12 ticks (0.4 s)**; lifetime `45 s`; **invisible** to enemies (friendly: faint dark-green leaf glint). Max **2 live snares per player**. Cost `40` credits + `5` biomass.
- **Trigger:** enemy entity crossing the tile at **effective speed ≥ `260 u/s`** (the Flow floor — snares punish *speed*, not presence; the bin law of §1.7 then applies).
- **Effect:** binned root/slow per §1.7 + `25` vine damage + **momentum channel zeroing** (Flow instantly broken — speed floor violated, tech window expires). Roots are **not** dash-breakable (Layer 4 cannot break a root; dash is disabled while rooted).
- **Counterplay to the counter:** snares are destroyed by AoE damage (mortar, Domino trunk, Gaia growth) and revealed for 2 s by the TECH-1 ley-line ping (solar aura pulse) within 6 tiles — a suspicious Flow player can pre-clear a corridor at the cost of tempo (standing still to ping breaks their own Flow). A snared victim's teammates see the trigger glint.
- **Why it's fair:** the owner predicted a *lane*, spent credits, and forgoes the slot; the Flow player's trail (visible 2 s post-Flow) is exactly the intel a trapper needs.

#### 1.8.2 Cryo-Nets (SWAT tier 3 / Eco-Ranger tech)

- **Fired** as a projectile: `700 u/s`, 8-tile range, `0.5 s` flight (readable), `1.5`-tile AoE on landing. Police Station tier 3 grants it to the owner's *allies*.
- **Effect on Sprouts:** `0.40` slow for **2.5 s (75 ticks)** — long enough to outlast one Thorn-Skip conversion (the skip consumed the *first* slow; a *second* net applied during the burst window re-slows, because the 8-tick skip lockout plus consumed-slow rule means one net is skippable, **two overlapping nets are not**) + `15` chill damage + **momentum friction doubled** (`0.78 → 0.61`) for the duration — surf tails die in ~2 ticks, recoil-glide stalls, the `260 u/s` Flow floor becomes unreachable.
- **Cost/rhythm:** cooldown `6 s` (180 ticks); max 2 carriers per team-side structure; visible blue-white lattice in flight — **parryable** by Axe-Parry at the cost of the parry cooldown (rock-paper-scissors: net → parry → point-blank laser → surf).
- **PvE:** Cryo-Nets root Bulldozer Mechs for `1.0 s` — the LAW side of the tree is the anti-Mech answer.

#### 1.8.3 The trapper's full answer to a Flow demon

1. Read the trail (visible 2 s post-Flow) → predict the lane.
2. Pre-arm a Vine Snare mid-lane, hidden in a Spike wall's shadow.
3. Hold the Cryo-Net; fire *after* they dash (the skip bait is exhausted).
4. If they survive via parry, the point-blank laser still lands — and a *baited* laser is exactly what a great surfer eats. Mastery vs mastery, inside one deterministic tick budget.

### 1.9 Layer 5 — Flow State

- **Trigger:** chaining **3+ distinct momentum techs** (any of: surf, recoil-glide tick streak ≥ 3, dash-break, wall-slam ricochet, grove-glide streak ≥ 3) within a rolling **90-tick (3.0 s)** window while **never letting effective speed drop below `260 u/s`** at any sampled tick.
- **Reward:** 15-tick (0.5 s) grace on entry, then Flow persists while conditions hold:
  - `+15%` melee/chop speed: melee cooldown `0.5 s → 0.425 s` (13 ticks instead of 15), chop tick progress ×1.15.
  - Visual: faint emerald wind trail (client particle layer, `< 30` particles budget); soft chime layered under footsteps.
  - Flow grants **no movement speed itself** — it only rewards Layer 1–4 play, keeping the cap honest.
- **Exit:** speed dips below `260`, stunned/rooted/snared, or the 90-tick window expires without a new tech. Exit is silent except the trail fading.
- **Flow meter UI:** a thin emerald ring around the XP bar fills per tech; the *conditions* are visible, the *timing* is the skill.
- **Why counterable (G3):** Flow requires sustained ≥ `260 u/s` — exactly the profile Vine Snares and Cryo-Nets are tuned to catch. Forcing a Flow player to dodge a Snare usually breaks the `260` floor. Flow also paints them on the enemy minimap (trail visible 2 s after Flow ends) — loud power, self-endangering.

### 1.10 Layer/Tech/Counter matrix (one page)

| Tech | Input | Skill window | Peak composed speed | Hard counter |
| :--- | :--- | :--- | :--- | :--- |
| L1 Walk/Sprint | WASD+Shift | — | `320` | any slow |
| L2 Grove-Glide | `1` mid-sprint | 6-tick buffer | `~350` | Cryo-Net on lane |
| L3 Knock-Surf | face impulse + sprint | **1 tick (33 ms)** | `~543` | bait-shot; slam-reflective Mech |
| L3 Recoil-Glide | mortar fire in motion | 12-tick rhythm | `~415` | Cryo-Net, Vine Snare |
| L3 Rocket-Gap | mortar during dash | dash's 10 ticks | `575 →` glide | wall lines, Mechs |
| L4 Thorn-Skip | `Space` while slowed | slow duration | `+80` burst, 18-tick tail | roots/snares (unbreakable) |
| L5 Flow State | 3+ techs, ≥ `260 u/s` | 90-tick chain | — (`+15%` chop) | Snare + Cryo-Net pairing |
| Wall-Slam (§2.3) | aim knock into wall | impulse aim | — | don't stand near walls; GaiaTitan |
| Perfect Bloom (§2.1) | release timing | 6 ticks | — | pressure (interrupts charge) |
| Axe-Parry (§2.2) | `E` tap timing | 5 ticks | — | point-blank fire; Brutes |
| Domino Timber (§2.4) | chop direction | ±30° fall line | — | 1.2 s dodge; don't line your groves |
| Secondary Power (§2.5) | `R` | 7 s CD | — | root (Thorn Lance) counters sprint; Arc Bolt punishes clumps; Chakram punishes corridors |

---

## 2. Skill-Expressive Combat

### 2.1 Perfect Bloom Window

- **Window:** `0.20 s` = **6 ticks**. Applies to `Space` class abilities (Razor Dash, Seed Burst, Titan Stomp, Warden Overgrowth, Solar Flare) at *release* (press-and-hold up to `0.8 s`, then release), and to `E` chop *swing release* (hold `E` up to `0.5 s` charge, release to swing).
- **Perfect release** (within 6 ticks of full charge): effect × `1.5` (damage, heal, dash distance, sapling count) + crisp chime + one-petal flash. Early/late release: base effect. Converts the currently-mashable `E`/`Space` into a rhythm input with a readable charge arc (client draws a 6-tick "bloom arc" only after 10 uses — teach, then hide).
- **Energy:** charge holds Energy at cost but refunds **50%** on Perfect — a per-swing economy for rhythmic players.
- **Counter-tell:** charging players glow faintly (visible charge, 0.5 s); the chime is global-audible within 8 tiles.

### 2.2 Axe-Parry / Deflect

- **Window:** `0.15 s` = **5 ticks** (the swing's 2 active ticks + 3 pre-ticks). Activated by an `E` **tap** (tap-vs-hold disambiguates Parry from Bloom charge; tap threshold `< 6 ticks`).
- **Effect:** an incoming projectile (Seed Dart `900 u/s`, Police Bullet `1000 u/s`, turret `1100 u/s`) within `MELEE_REACH × 1.25` (~1.6 tiles) and a **±45° frontal arc** is **deflected**: ownership flips to the parrying player, velocity becomes `×1.25`, direction = reflect-about-swing-arc-normal, auto-aimed at the nearest enemy-faction entity within 12 tiles (manual aim if a direction key is held at the parry tick).
- Parry does **not** refund melee cooldown: a successful parry *sets* `melee_cooldown = 0.5 s` (you traded your swing for the deflect).
- **Lockout:** parry success grants an 8-tick (`0.27 s`) parry lockout; a whiff is just the normal melee swing + its cooldown. Zero Energy cost; the timing risk is real.
- **Determinism:** deflection flips `Projectile::owner` and resolves at the *projectile's collision tick*, before damage, so replays are stable.
- **Counter:** bullets fired from within 3 tiles give sub-9-tick flight time — inside human parry reaction (~10–12 ticks) — so point-blank shooters beat parries; parry is a mid-range dueling tool. Chainsaw Brutes' melee cannot be parried (projectiles only).

### 2.3 Wall-Slam Crits

**Definition:** turning enemy momentum into damage by placing them into geometry.

- When an entity's momentum carries it into a **Vine Wall, Spike Wall, or Mature/Ancient/Golden Tree** collision at **impact speed ≥ `240 u/s`** (post-friction, measured as `|v_total|` at the collision tick), a **Wall-Slam** triggers:
  - **Impact damage:** `(impact_speed / 480) × 55`, rounded — `28` at `240 u/s`, `55` at the soft cap. Applied *in addition to* the wall's own contact effects (thorns/poison).
  - **Stun:** `0.5 s` = **15 ticks** (`stunned` status; blocks input motion, momentum decays with friction `0.5` — the victim skids visibly).
  - **Slammer credit:** the last entity to apply a hostile impulse to the victim within the previous **30 ticks (1.0 s)** is credited the kill/damage and a bounty feed line ("`Oak slammed Leshy_04 into a Spike Wall — 41`").
- Walls take `25%` of impact damage back (structures degrade from being used as weapons — G3/G5).
- **Direction requirement:** impact within `90°` of the impulse direction the slammer applied — the slammer genuinely aimed the victim; incidental bumps `< 240 u/s` do nothing.
- **Immunities & reflection:** GaiaTitan (knockback-immune) and dashing Sprouts (i-frames) cannot be slammed; Bulldozer Mechs are **slam-reflective** — slamming a Mech reverses `0.6 ×` impulse onto the slammer.
- **Design intent:** melee stops being an HP race and becomes positional — Police turrets and Spike corridors become *slam arenas* their owners must think about, and every knockback source becomes a weapon the victim's enemies can also use.

### 2.4 Domino Timber

**Definition:** felling a tree as an aimed, chainable area weapon — the "physics goblin" signature moment.

- **Trigger:** the final chop of a **Mature, Ancient, or Golden** tree while the chopper's facing/swing direction is within **±30°** of the fall line (you chop "into" the fall). A ranged kill (mortar/turret) on the last HP yields a *random* fall direction — no aim, denying the setup.
- **Telegraph:** **36 ticks (1.2 s)** — trunk creak + tilt sprite + canopy shake. Generous by design: a skill gate, not a hitbox trap.
- **Crush resolution:** the trunk falls as a **3-tile directional crush zone** in the swing direction, resolving over **9 ticks (0.3 s)** in 3 deterministic sub-steps of 1 tile each (ticks +3, +6, +9):
  - **Damage:** `60` (Mature) / `90` (Ancient) / `120` (Golden) per entity/structure in each crushed tile, applied once per entity.
  - **Knockback:** `300 u/s` impulse away from the trunk axis — feeding Wall-Slam combos: the mastercombo is *Domino → knock enemy into their own Spike wall*.
  - **Structures:** enemy structures take full damage; **own** structures take `25%` (forgiving friendly fire).
- **Cascade hops (unified geometric decay):**
  - **Tree→tree domino:** a falling trunk hitting another Mature+ tree fells it in the same direction — a grove domino line, each hop's damage at `×0.6` of the prior hop (GDL-1, §3.1), terminating at depth 4.
  - **Wall Shatter:** a trunk crashing onto a Vine/Thorn Wall shatters it into a **360° thorn shrapnel burst**: 12–18 physical shards, 2-tile radius, each shard `0.5 × wall-remaining-HP / 10` damage + knockback impulse (the burst *throws* everyone); each sharded target gains a **Poison stack per shard hit** (stacks decay 1/2 s) — the wet-like primer for Chains 1/6/7 (§3).
- **Cost & balance:** a dominoed trunk drops only `50%` wood (you traded resources for area damage) — anti-farming-balance.
- **Bosses:** Bulldozer Mechs and Mega-Lumberjacks take only `25%` of Domino damage, but a Domino hitting a **CEO Polluter** applies the full impulse + a 6-tick stagger — the intended PvE set-piece.
- **Bio-Engineer synergy (hop 3 of Chain 4):** a Bio-Engineer (GROVE-3 class path) standing in the cascade converts each nearby poison stack tick into `0.6×` healing for themselves and allied flora; each healed Sapling within 8 tiles gains +1 instant growth stage (then the chain fizzles — depth floor, §3.1).

---

### 2.5 Secondary Powers (`[R]` / right-click) — supplemental, as-built

**Status: shipped.** Each lineage owns one mid-cooldown combat verb, fired via the POWER hotbar slot or the `R` key at the cursor (`client/js/main.js` `useSecondaryPower` → `ClientMsg::UseSecondaryPower { world_x, world_y }` → `World::perform_use_secondary_power` in `crates/sim/src/step.rs`). Constants live in `crates/sim/src/config.rs`: `SECONDARY_POWER_ENERGY_COST = 20⚡`, `SECONDARY_POWER_COOLDOWN_SECS = 7.0`.

| Lineage | Power | Effect (values from `hud.js` `SECONDARY_TIPS`, verbatim) | Projectile |
| :--- | :--- | :--- | :--- |
| Sproutling / Guardian (Warden, Grove Warden, Gaia Titan) | **Thorn Lance** 🌿 | piercing root-lance that roots enemies 1.5 s and heals nearby friendly trees/structures +25 HP | `ProjectileKind::ThornLance` |
| Bio (Bio-Engineer, Bio-Architect, Eco-Mogul) | **Arc Bolt** ⚡ | chain lightning to up to 3 nearby enemies that also overclocks your turrets/stations (+fire rate, `overclock_secs`) | `ProjectileKind::ArcBolt` |
| Stalker (Raider, Woodland Stalker, Apex Stalker) | **Gale Chakram** 🌪 | returning boomerang disc that hits on both passes and grants 1.5 s of Overdrive speed | `ProjectileKind::GaleChakram` (dual-pass: the returning leg re-hits targets it crossed) |

**Style-layer joints (G7/G8):** the power is a *distinct style verb* for the Eco-Combo registry (`chains.rs`) — weaving `[R]` between chops, dashes, and parries climbs the distinct-verb count exactly like a Layer-3 tech. The HUD exposes the live cooldown via `SelfHudState.secondary_cooldown_remaining` / `secondary_max_cooldown` on the bottom-center POWER slot; `KeyR` is intentionally unmapped for slot selection so key auto-repeat can never re-select slots.

---

## 3. The 8 Signature Chainable Combos ("Legal Exploits") & the Geometric Decay Law

### 3.0 What a "Legal Exploit" is

A **Legal Exploit** is a chain the game *permits* but never *teaches*. Each one is:

- **Discovered, not instructed** — the first hop is always visible physics; the *link* between hops is only in the player's head.
- **Legal by construction** — sanctioned rules only; no glitch, no desync, no bug. Exploiting the *letter* of the ecosystem's law, like tax law.
- **Loud** — every chain has a **Visible Tell** (G3/G8). A master running a chain is a walking bounty target.
- **Bounded by arithmetic, not nerfs** — the Geometric Decay Law guarantees no chain compounds infinitely. We never hotfix a fun chain to death; geometry does the balancing.
- **Counterable** — every chain has a counterplay a *knowing* weaker opponent can execute without any pip investment.

**Contract for every chain (all 8 follow this schema):**
`Trigger → Hops → Payoff → Decay (δ = 0.6, depth ≤ 4) → Visible Tell → Counterplay`

### 3.1 The Geometric Decay Law (GDL-1) — unified

> **LAW (GDL-1):** *Any quantity — damage, heal, energy, slow, harvest multiplier, aggro, credit income — that passes from one chain hop to the next is multiplied by* `δ = 0.6` *before being applied, and the chain terminates at* `MAX_CHAIN_DEPTH = 4` *hops (depth 0…4, five links).*
>
> `Output(n) = Output₀ · 0.6ⁿ` → closed-form ceiling `Σ_{i=0}^{4} 0.6ⁱ = (1 − 0.6⁵)/0.4 = 2.0625×`
>
> A 1st-order payoff of 100 becomes 60 → 36 → 21.6 → 12.96 → 7.78. Chains get you a burst, never a perpetual-motion machine.

**Constants (new `config.rs` block):**

```rust
pub const CHAIN_DECAY: f32            = 0.6;    // geometric multiplier per hop (unified)
pub const MAX_CHAIN_DEPTH: u8         = 4;      // hops past this are positional-only
pub const CHAIN_CEILING_ANALYTIC: f32 = 2.0625; // (1-0.6^5)/0.4 — assert target in tests
pub const CHAIN_BURST_CAP_FRAC: f32   = 0.85;   // one chain ≤ 85% of a target's max HP
```

**Why 0.6 and not 0.5 or 0.7:** at `0.5` the ceiling is `1.94×` and hop-3 output (`0.125×`) is imperceptible — chains feel flat. At `0.7` the ceiling is `2.53×` and a lucky 3-link (`2.19×`) already exceeds the entire `0.6` budget. `0.6` centers the band so the *felt* experience (hops 1–2 do the work, hops 3–4 are gravy) matches the *math*. **Exploit Budget Invariant:** theoretical ceiling `2.06×`; practical mastered ceiling ≈ `1.6×` (perfect 5-link chains require 4 consecutive conditional conversions, each ≥ 20% human error: `2.06 × 0.8⁴ ≈ 0.85×` above the two-link `1.6×` case). Design target: a mastered engine feels `1.5–2×` as strong as mashing, never `3×+`.

**Decay & depth table (multiplier on the entry move's damage/impulse/proc-chance):**

| Hop (depth) | Multiplier | Cumulative output (× base) | Cumulative proc chance (base `p` = 25% mortar-sprout) |
| :---: | :---: | :---: | :---: |
| 0 (entry) | 1.00 | 1.00 | 25.0% |
| 1 | 0.60 | 1.60 | 15.0% |
| 2 | 0.36 | 1.96 | 9.0% |
| 3 | 0.216 | 1.976 | 5.4% |
| 4 (cap) | 0.1296 | **2.0625** | 3.24% |

**Proc-family tuning table (launch set):**

| Proc family | Base trigger | Hop-1 effect @ 0.6× | Hard cap per chain |
| :--- | :--- | :--- | :--- |
| Seed Mortar sapling sprout (`MORTAR_SAPLING_CHANCE = 0.25`) | on mortar direct hit | 15% chance, 0.6× damage sapling-thorn | ≤ 3 trees per `chain_id` |
| Razor Dash wall-slam crit | knock into structure @ ≥ 240 u/s | 27 dmg (0.6 × 45 `RAZOR_DASH_DAMAGE`) | 1 crit per wall per chain |
| Cryo shatter (slow → hit) | target slowed + hit lands | 0.6× hit as bonus true damage | 1 shatter per slow instance |
| Titan Stomp sapling burst (`TITAN_STOMP_SAPLINGS = 3`) | stomp lands | depth-1 saplings, no damage | depth-1 only, never depth-2 procs |

#### 3.1.1 The Chain Ledger (per-hit chain tracking)

Every proc-generating hit carries a chain record attached to the damage/impulse event:

```text
ChainRecord {
    chain_id:  u32,        // globally unique, from the sim RNG stream (deterministic)
    depth:     u8,         // 0 for the initiating (player-authored) hit
    source_id: EntityId,   // entity that emitted this hit
    origin_id: EntityId,   // the player-authored root of the chain
}
```

Hard rules (each maps to an assert in `crates/sim/src/tests.rs`):

1. **Player-authored attacks spawn at `depth = 0` with a fresh `chain_id`.** Only `depth = 0` hits roll on-hit proc chances at full probability.
2. **Derived procs inherit the same `chain_id`/`origin_id` with `depth + 1`.** A target can never be hit twice by the same `(chain_id, depth, tag)` — kills "A procs B, B procs A" ping-pong cycles outright.
3. **`depth > 4` → structural/positional effects only, zero damage, zero procs.** A 5th-hop mortar sapling still sprouts a tree (terraforming may chain; *damage* may not).
4. **Self-closure:** `source_id == target_id` → the proc is dropped (no recoil → self-slam → recoil loops).
5. **Two distinct `chain_id`s never decay each other.** Cross-chain interplay is the skill ceiling; intra-chain decay is the guardrail.
6. **Hops count transfers, not actions.** Base systems always pay full price; only the emergent echo decays. If two chains intersect at one moment (lightning hits a poisoned, slowed target), the single applicable `δ = 0.6` applies once, never `0.6²`.
7. **Global floor:** no chain hop applies less than 1 effective point of anything. Below the floor the chain *ends*, visibly (the arc fizzles with a spark particle).

#### 3.1.2 Anti-runaway corollaries (GDL-C)

- **C1 (Feedback Interrupt):** any chain whose output *refuels its own trigger* (energy gain feeding the Solar grid that fired the arc; credits buying stronger nets) applies an extra `δ_env = 0.85` per full cycle. Self-feeding loops decay faster than feeding loops. You can prime a pump; you cannot build a waterfall.
- **C2 (Loudness Scales):** chain output above 150% of the base system's value paints the actor on the **Bounty Board** and emits an aggro ping to the wave director's targeting layer (`observe_count` untouched — a targeting hint, never a spawn hack). Power attracts the Iron-Tooth.
- **C3 (Positional Supply Lines):** geometry-dependent chains (ley-lines, grove auras, wall adjacency) are bounded by the *physical fragility of their nodes* — destroy one node and the chain breaks at that hop. The counter is always "shoot the glowing thing."
- **Anti-farm rider:** chain damage against the same target is subject to per-target `(chain_id, depth, tag)` dedup — a stationary dummy gains you at most `2.06×` once per cooldown cycle, identical to a dodging duelist. **Chain power is dodge-tell-gated, not dummy-gated.**

#### 3.1.3 Cycle prevention — the three killer loops and their kills

| Adversarial loop | Why it can't run away |
| :--- | :--- |
| Mortar → sapling → GROVE aura overcharges turret → turret procs mortar | Turret shot is `depth ≥ 1`: proc chance `0.6^depth × 25%` (3.24% at depth 4), damage 13%; DPS converges geometrically; `chain_id` dedup stops double-procs. |
| Knockback A slams B into a wall; the slam re-knocks B into A's teammate | Re-knock inherits `depth + 1`. At depth 5 the impulse is positional only (juggling stays *expressive* — displacement scales — while damage converges). Depth-5 hits can't proc. |
| Cryo slow → shatter → AoE proc → re-slow (perma-lock) | Re-application checks `(chain_id, depth, "slow")` dedup **and** the strongest-slow-wins rule; a target is slowed at most `1.5 s + depth-scaled remainder` per chain; the root-immunity timer (§1.7) fires after any root. |

**Time-decay is not chain decay.** Non-hop, wall-clock decays keep their own constants and never interact with `CHAIN_DECAY`: rubble/loot `0.7×/10 s`, egg value `0.7×/30 s`, bounty fade `0.5×/min`, volatile-biomass rot `1 unit/10 s`, aggro re-evaluation windows (§3.6). Chain hops are *event-to-event* transfers; time decay is *perishability*. One spelling per concept.

### 3.2 Chain 1 — The Ley-Line Overcharge (TECH + LAW) ⚡

**Concept:** base-building becomes circuit design. Solars within 6 tiles arc visible lightning; the grid overclocks turrets; wet targets fork the damage onward.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Place a 2nd Solar Capacitor within `SOLAR_AURA_TILES = 6.0` tiles of another. A golden energy arc (bezier lightning, idle flicker) snaps between them. |
| **Hop 1 — Grid Formed** | 2 Solars: the arc conducts +1 shared Energy/s between panels (energy pools, not duplicates); both panels gain `+15%` smog absorption. Tell: constant hum + arc flicker. |
| **Hop 2 — Overcharge** | 3+ Solars chained (or 2 Solars + 1 Eco-Turret / Police Station terminating the line): the terminal defensive structure's **fire rate doubles** (`interval × 0.5`) while ≥ 3 nodes stay alive and within 6 tiles each. Turret barrel glows white-hot with heat shimmer. Saturates at 3 nodes — panels 4–5 add redundancy (survivability), not DPS; greedy overbuild is a *defense* choice. |
| **Hop 3 — Arc Discharge** | An Overcharged turret bullet striking a target carrying **Wet** (standing in Acid Rain, Gaia Bloom mist, or Cryo-shatter puddles) forks **Chain Lightning** to up to 3 nearest enemies within 5 tiles, each fork at `0.6 ×` bullet damage, decaying again per subsequent fork. Wet is consumed on fork. |
| **Payoff** | A 5-node ley-line with a Police Station terminal during Acid Rain: doubled laser cadence + 3-target forks at 60% damage ≈ 2.8× effective DPS *against wet clumps only*. Area-denial engine, not a single-target buff. |
| **Decay** | `δ = 0.6` per fork hop (§3.1). Fire-rate doubling applies once (hop 2 saturates). C1 self-feed `δ_env = 0.85` on the energy→grid refuel cycle. |
| **Visible Tell** | Golden arcs across the base, white-hot barrels, rising electrical hum, forked mini-lightning on every hit. **Bounty ping (C2) fires at 4+ nodes.** |
| **Counterplay** | ① **Shoot the middle panel** — the ley-line is a *series* circuit; destroy one node and both halves drop to hop 1 or 0. Panels are only `220 HP`. ② **Don't fight in the rain** — stay dry and hop 3 never triggers. ③ **Seed-Mortar the grid** (AoE 2 tiles clips clustered panels); a Bramble Sapling (Chain 3) sprouting inside the line reroutes their chain into rooted chaos. ④ A Koschei's-Duck-class cryptid eats one arc node and flees (living-world counter, Loop 3). |

### 3.3 Chain 2 — The Pyro-Sequester Paradox (Thermostat Exploit) 🌡️🔥

**Concept:** weaponize the climate *deliberately*: burn the world to bait the boss, then flash-cool at the perfect moment to bank a 4× harvest. Arsonist arson-investigator in one Sprout.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Spike **local Fever**: burning Biomass at a Cursed Relic brazier, letting Brutes chainsaw a dense rival tree-line, or *failing to trim* your own overgrown grove pushes the local micro-climate past **23.5°C** (micro-climates are a 16-tile-radius local ±4°C overlay on the lagging global temperature). |
| **Hop 1 — Fever Bloom** | At local ≥ 23.5°C, moisture + heat breeds **Mutant Spore Blooms**: fungal patches spawning volatile spore-pods. Spore-pod burst = small poison AoE + Fever +0.5°C locally (self-feeding → C1 `δ_env = 0.85` per cycle: the fever spike plateaus, it cannot run to Catastrophe alone). |
| **Hop 2 — Bait the Iron-Tooth** | Lumberjack pathing gains heat/destroyable-biomass weighting at Fever — Brutes and the CEO Polluter drift toward the *hottest, densest* flammable area. A Pyro player parks Fever over a **rival's** base; the wave director's next Brute/Mech spawn targets *their* turret line. |
| **Hop 3 — Flash-Cool (the heist)** | While the enemy base is chewed, pop the **Golden Eco-Shrine's active: Gaia Surge** (gated by GROVE pips) — instant local `-6°C` in an 8-tile aura + Gaia Bloom rains for 5 s. Temperature slams from 23.5°C to < 18°C: **Gaia Bloom triggers in your zone.** |
| **Payoff** | **4× harvest yield** on all wood/biomass gathered inside the flash-cooled Bloom aura for its 5 s window (~20–40 wood-equivalents if pre-positioned: trees pre-chopped to half, shrine centered, route planned) — plus lootable rubble from the rival's chewed base (Chain 5). |
| **Decay** | `δ = 0.6` on the income chain: 4× on the first tree, 2.4× the second, 1.44× the third (the harvest multiplier decays per consecutive harvest inside one Bloom — reward the *tightest* routing, not AFK-in-aura). Fever side decays via C1 (0.85 per spore cycle). |
| **Visible Tell** | Local heat **shimmer + orange-red vignette** for anyone in the Fever zone; spore-pods glow sickly chartreuse and pop audibly; the Gaia Surge is a screen-wide white-green flash visible across a quarter of the map; the shrine charges with a golden ring filling over 2 s before Surge fires. |
| **Counterplay** | ① **Kill the shrine before the Surge completes** (2 s channel, loud, glowing, 400+ HP — and Brutes are already in the area). ② **Cold-War denial:** a rival Eco-Turret with TECH-2 cooling arrays drags local Fever down 1°C/s. ③ **Don't take the bait:** the defender sees their own Fever vignette and can evacuate/repair or stay cold by interleaving Fire-Break clearings instead of dense flammable groves. ④ **Reflect the boss:** knock-surf a Brute (§1.5) *back at the Pyro's own shrine*. |

### 3.4 Chain 3 — The Offensive Terraforming Loop (Mortar → Grove → Vine) 🌱➡️🧱

**Concept:** combat *is* landscaping. Every mortar shell is a seed; every seed near a wall becomes a trap; every trap feeds your economy. You fight over ground the fight itself is growing.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Seed Mortar shell lands on open ground or a wild/young tree — the existing `MORTAR_SAPLING_CHANCE = 0.25` sprouting rule, now *visible and aimable* (shell trails green motes, sprout erupts with a soil-spray burst 0.5 s after impact). |
| **Hop 1 — Overcharged Sprout** | If the mortar fires from inside a Ley-Line (Chain 1 hop 2) or GROVE-2 aura, the chance rolls `0.25 → 1.00` and the shell sprouts **two** saplings (clump). |
| **Hop 2 — Bramble Mutation** | Any Sapling within **3 tiles of a Poison Thorn Wall** (either owner's — walls mutate whoever's flora is nearby) instantly mutates into a **Bramble Sapling**: dark-purple bark, thorned canopy. |
| **Hop 3 — Rooted Aggression** | Bramble Saplings are hostile flora: any enemy (or Lumberjack) that attacks, chops, or **sprints** within 1.5 tiles gets **rooted 0.8 s + 1 poison stack**. Chopping a Bramble yields *biomass* instead of wood (feeding Chains 6/7). Brambles mature into Bramble Trees that spit thorns at Lumberjacks autonomously. |
| **Payoff** | Denial + economy: a 4-shell barrage behind an enemy's own wall-line converts their safe harvesting corridor into a rooted, poison-ticking no-man's-land — and the biomass they must chop out of it *feeds your* chains. Territory painted by ballistics. |
| **Decay** | `δ = 0.6` on ecological output: each flora generation passes `0.6×` mutation charge — a Bramble Sapling sprouted *from* a Bramble Tree's own thorn-spit is a `0.36×`-strength Bramble (0.4 s root, 60% thorn damage), hard-limited by the depth cap at generation 4. Corridors can't self-seed into an impassable map. |
| **Visible Tell** | Charged shells trail green motes; Bramble mutation is an audible *crack-hiss* + purple-black color shift visible at range; rooted victims show thorn-vines gripping their feet. Enemy groves literally turn purple in front of them — the terraforming is the taunt. |
| **Counterplay** | ① **Burn the corridor:** any fire/Fever source clears Brambles at 2× speed (dry tinder). ② **Wall discipline:** don't build Thorn Walls adjacent to wild tree lines — the mutation is symmetric; your own wall can be hijacked into *their* Bramble farm. ③ **Ranged cleanup:** drone lasers and turret bullets pop saplings in one hit (`20–35 HP`) — a LAW-heavy rival sterilizes the ground. ④ **Walk, don't sprint:** roots only grab sprinters and attackers (deliberate anti-speed-demon, Pillar 5). |

### 3.5 Chain 4 — The Domino Timber Cascade (Ancient → Wall → Shrapnel → Overgrowth) 🌳💥

**Concept:** one axe swing detonates into a base-wrecking chain reaction. (The melee skill-gate — telegraph, crush zone, damage, tree-to-tree domino — is fully specified in §2.4; this entry adds the cascade hops.)

| Field | Spec |
| :--- | :--- |
| **Trigger** | An **Ancient World Tree** (or Golden Shrine tree) falls (final chop, mortar kill, or Brute smash) with its 2-tile trunk aimed at a **Vine/Thorn Wall** deliberately planted in the fall line. |
| **Hop 1 — Wall Shatter** | Impact shatters the wall into a 360° thorn shrapnel burst: 12–18 shards, 2-tile radius, each shard `0.5 × wall-remaining-HP / 10` damage + knockback impulse (the burst *throws* everyone). |
| **Hop 2 — Mass Poison** | Every sharded target gains a **Poison stack per shard hit** (decay 1/2 s). Poisoned targets emit green drips — the wet-like primer for Chains 1/6/7. |
| **Hop 3 — Bio-Engineer Overgrowth** | A **Bio-Engineer** (GROVE-3 evolution) standing in the cascade converts each nearby poison tick into `0.6×` healing for themselves and allied flora; each healed Sapling within 8 tiles gains +1 instant growth stage (then the chain fizzles — 1-point floor). |
| **Payoff** | A single felling in a contested wall-line: ~80–140 AoE damage, 6+ poison stacks on a clumped push, a knocked-back scatter that breaks their formation into your turret arcs, and your saplings instantly maturing into tree cover. Defensive economy built out of their aggression. |
| **Decay** | `δ = 0.6`: shard damage → poison stack (0.6× shard) → Overgrowth heal (0.6× tick) → growth-stage bonus (0.6× heal, floored at 1 point, then the visible green-spark fizzle). One tree, one cascade, one wave of echo. |
| **Visible Tell** | Full 1.2 s telegraph (crack, canopy shake, lean); the wall glows deep green as it "charges" the cascade; shards are white-green splinters with trails; the heal aura is a pulsing verdant ring. Anyone who knows the game is already sprinting at the crack. |
| **Counterplay** | ① **Dodge the fall line** (1.2 s is a skill gate, not a hitbox trap). ② **Don't clump behind your own walls** vs. a Bio-Engineer near an Ancient — formation discipline. ③ **Chop the wall first:** the cascade needs *both* components; a LAW drone strips the Vine Wall safely from range. ④ **Ranged felling denial:** kill the Ancient's last HP with a mortar and the fall direction is random — no aimed setup. |

### 3.6 Chain 5 — The Guild-Bribe / Pied-Piper Exploit (Boss Kiting) 🐀👑

**Concept:** you can't kill the CEO, but you can *deliver* him. Aggro manipulation as a weapon; the boss is a slow, 3000-HP missile you aim at other people.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Generate **Noise**: structure-spam (5+ builds in 8 s), Cursed Relic actives, or deliberately burning flammable stockpiles — an aggro ping on the wave director's targeting layer (visible to the piper as a widening red ripple, *audible* to everyone as literal noise). |
| **Hop 1 — Contract the Wave** | The next Chainsaw Brute / Mech / CEO spawn weights toward the noisiest flammable sector — which you have sited on the *approach path* to a rival's base. |
| **Hop 2 — Knock-Surf the Handoff** | Stand in the path; when the Brute's AoE smash winds up (1 s tell), **Dash INTO the shockwave** at the right tick — the impulse *adds* to your velocity instead of knocking you back (§1.5). You surf at composed ~`543 u/s`, and critically the **boss re-targets whatever you surf past** — you're dragging a wrecking ball on a leash. |
| **Hop 3 — Surf-by Delivery + Rubble Looting** | The smash lands on *their* turret line / walls; destroyed structures drop **lootable rubble piles** (wood + biomass + Carbon Credit shard chance) that *anyone* — including you, arriving at full speed — can grab first. |
| **Payoff** | Their turret grid deleted by their own wave budget; you extract 30–80 wood-equivalent + credits from the rubble; the boss (still aggroed *there*) keeps chewing. Tempo theft, zero kill-credit risk — the ultimate non-combat PvP. |
| **Decay** | `δ = 0.6` on **aggro persistence**: every 2 s the piper isn't re-emitting noise or in smash range, the boss's lock on the delivered target decays 40% per window — by ~6 s it re-evaluates to the actually-loudest source (often the smashed base's alarms — emergent self-sustain, but C1's `δ_env = 0.85` applies so it settles, never loops). Rubble value is *time-decay* (0.7×/10 s) — loot fast or the forest reclaims it. |
| **Visible Tell** | Extremely loud: the noise ripple is a visible expanding red ring from your structures; the boss has a golden tether-line to its lock-on target visible to all; rubble glows amber. Rivals *see the leash being handed to them*. |
| **Counterplay** | ① **Silence the piper:** kill or mortar the noise sources (spammed structures are cheap HP). ② **Break the leash:** stand still and quiet — the decay window is short; hugging a Solar grid's hum (1 node only) can *mask* your own noise signature (inverting Chain 1's tell into camouflage). ③ **Feed the boss back:** Cryo-net the Brute mid-surf to root *it* (Chain 6) — the tether snaps to the frozen noisiest target: the piper. ④ **Rubble tax:** a defending Eco-Turret auto-collects rubble in its radius before looters arrive (TECH-2 pip). |

### 3.7 Chain 6 — The Cryo-Net Debt Prison (LAW + Cryo economy) ❄️⛓️

**Concept:** SWAT cryo-nets don't just slow — they *freeze and hold* targets in a debt of kinetic energy the LAW player can later spend. Cold as a battery; crime as a business.

| Field | Spec |
| :--- | :--- |
| **Trigger** | A SWAT drone (LAW-1 path) fires a **Cryo-Net** (§1.8.2) at a target already carrying ≥ 1 **Wet or Poison stack** (primed by Chains 1/2/4). On a *primed* target the net **flash-freezes**: full **1.5 s root** instead of slow, and the target's *momentum at freeze-time* is banked. |
| **Hop 1 — Kinetic Debt Ledger** | Each frozen target's banked momentum (speed × mass; Lumberjacks are heavy) is credited to the LAW player's Cryo Capacitor: a **momentum-debt meter** rendered as frost-runes filling on their Police Station. |
| **Hop 2 — Cold Judgment (the spend)** | The LAW player triggers **Cold Judgment** — all stored debt converts at `0.6×` into: (a) a radial **shatter-burst** from the frozen statue (re-applying the momentum as a radial shove to everyone near — including the victim's rescue allies), and (b) **Carbon Credits** at a flat exchange (debt × 0.6 / 10, hard-capped ~12 credits per full capacitor). Lumberjack kinetic debt pays *double* credits (heavy criminals). |
| **Hop 3 — Credit Funnel** | Those credits are exactly the 3×3 side-box currency — the LAW player **funds their tech tree by policing the battlefield**: freeze a Brute (Chain 5 synergy: a frozen Brute's tether debt pays out to the netter, punishing Pied-Pipers), shatter it, buy LAW-2, stronger nets… |
| **Payoff** | Area control + snowball-legal economy: a skilled netter in a hot lane banks 8–12 credits/min *from other people's violence*, not their own farming — the pacifist-capitalist build. |
| **Decay** | `δ = 0.6` (momentum → damage/credit conversion); the tech-funnel hop applies C1's `δ_env = 0.85` (credits refuel the netting apparatus) — the prison funds itself at 85% efficiency per cycle, needing ~4–5 warm-up cycles and never escaping the ceiling. |
| **Visible Tell** | Frozen statues are obvious (ice-blue, motionless, cracking); the station accumulates *visible frost-rune lights* (a public meter of the judgment burst's danger); the shatter has a 0.8 s frost-then-crack telegraph. **C2 bounty ping at 3 simultaneous frozen statues.** |
| **Counterplay** | ① **Don't fight wet near a SWAT grid** — dry players are only slowed, never frozen. ② **Shatter-safe spread:** rescuers see the statue's runes charging and must stay out of the burst radius — rescue is a positioning test. ③ **Free the frozen:** melee attacks on a frozen ally thaw them instantly (taking the shard hit yourself — a heroic trade). ④ **Kill the ledger:** the meter lives on the Police Station — destroy it and the debt is *refunded to the frozen victims as a thaw burst against the station's own allies*. Poetic. |

### 3.8 Chain 7 — The Biomass Fermentation Bomb (GROVE + Energy + Mutant Flora) 🧫🔥

**Concept:** biomass becomes a volatile fuel you *cook*. Ferment overgrown biomass in a Ley-Line-charged grove; harvest it as a rolling bio-detonation.

| Field | Spec |
| :--- | :--- |
| **Trigger** | A **Bramble Sapling / mutant grove patch** (Chain 3, or natural in Fever zones, Chain 2) is chopped → yields **Volatile Biomass** (purple dripping icon; does NOT stack past 10 units — inventory pressure is the design). |
| **Hop 1 — Fermentation** | Stand with Volatile Biomass inside a **Ley-Line grid's aura** (≥ 2 Solars) or a Shrine aura: the charge "cooks" the biomass over 8 s into **Fermented Spore-Slurry** (a visible 3-slot cooking rig floats above the player — they are a walking chemical weapon and look it). |
| **Hop 2 — The Toss** | Throwing the Slurry (`E`-throw, 6-tile gravity arc) creates a **Bloom-Boom**: a 3-tile Gaia-Bloom-grade spore explosion that (a) applies 3 Wet + 2 Poison stacks, (b) *sprouts 2 Bramble Saplings* (Chain 3's loop closes), and (c) dumps raw **Energy** (10 units at `0.6×` → 6) into any Solar the goop splashes — bio-battery tech. |
| **Hop 3 — Grove Cascade** | The Wet stacks prime Cryo-freeze (Chain 6) or Ley-Line arcs (Chain 1 hop 3); the fresh Brambles prime the Terraforming loop; the energy burst can re-fire the mortar that sprouts more saplings. The Bomb is the **hub chain** — the deliberate "everything connects here" node of the circulatory system. |
| **Payoff** | One 8-second cook + one throw = AoE debuff field + territory seeding + grid refuel + primers for two other chains. The combo-currency of the game: low raw damage (~35), massive *optionality*. |
| **Decay** | `δ = 0.6` across every outbound hop (energy, stacks, sprout strength). Volatile Biomass *rot in inventory* is time-decay, not chain decay: unfermented units rot at 1 unit/10 s — you cannot hoard the trigger; cook or lose it. The rot **smells**: audible/visible green stink lines — the Pillar-5 tell built into the resource itself. |
| **Visible Tell** | Cooking rig glow + burbling audio (8 s of loud "I'm doing something"); the thrown slurry is a huge purple gob with a trail; the Bloom-Boom is a chartreuse flash visible map-wide; a carrier drips visibly and anyone who's died to it once knows the drip on sight. |
| **Counterplay** | ① **Interrupt the cook:** any damage to the chef cancels fermentation and *drops the volatile biomass on the ground* (a lootable hazard for both sides). ② **Cleanse the goop:** fire/Fever clears spore-fields (one counter-language for all flora tech). ③ **Don't clump on the drip:** the throw is a 6-tile, gravity-arc, aimable-dodgeable grenade with a lob, not hitscan. ④ **Bounty:** C2 fires hard — carrying fermented slurry pings the board (a walking objective). |

### 3.9 Chain 8 — The Golden Goose Ransom (Shrine Economy + Credits + Kidnap) 🪿💰

**Concept:** the Golden Eco-Shrine doesn't just passively print credits (`SHRINE_CREDITS_PER_SEC = 2.0`) — its **Golden Egg can be stolen mid-lay**. High-speed "Goose-carrying" heists where the slowest, most exposed player becomes the richest target: a self-balancing anti-snowball machine disguised as a heist minigame.

| Field | Spec |
| :--- | :--- |
| **Trigger** | A Golden Shrine's **Golden Egg** timer completes (every 45 s of alive-uptime; triple chime + the egg physically appears on top). First player to touch it picks it up — **including enemies of the owner.** |
| **Hop 1 — The Goose Carry** | The carrier gains `+2 credits / 2 s` while carrying (the goose keeps laying; the *owner* gets nothing). The carrier is **encumbered**: walk-speed only (no sprint, no dash — knock-surf *impulses still work*, the skill loophole), and cannot build or use the hotbar. A slow, loud vault with legs. |
| **Hop 2 — The Ransom Split** | Delivery to *their own* shrine/portal banks the accumulated credits **+ a 15-credit bonus**. If the carrier is killed, the egg drops at 100% value plus their **active Relic and 30% of carried Wood** (unified death-drop rule, §4.3). If the *original owner* kills the thief, they reclaim the egg *plus the thief's accrued carry-credits* — theft is a bet, not a free lunch. |
| **Hop 3 — The Goose Chase (recursive)** | While a goose is loose, the kill-feed runs a public **Ransom Banner**; killing the carrier is worth a Bounty Board payout. Players converge; knock-surf relays, Cryo-Nets (trivially root a walk-speed carrier), and Bramble corridors (Chain 3 — routes pre-seeded by whoever planned ahead) all become chase tech. The egg's 4-minute despawn timer forces engagement. |
| **Payoff** | Up to ~30–45 credits for a successful full-map heist (a side-box pip and a half — meaningful, not game-winning) + the *opponent's* 2/s income shut off for the entire carry (tempo damage worth more than the credits). |
| **Decay** | `δ = 0.6` on **carry accrual**: credits-per-second compounds 2 → 1.2 → 0.72 across each 15 s carry-window (running *far* pays less than running *smart*). Egg value on the ground is time-decay `0.7×/30 s` (fights must resolve fast, no camping). The Ransom Bounty fades `0.5×/min` — the chase window is the first two minutes, then the world moves on. |
| **Visible Tell** | Everything: triple chime map-wide, golden egg sparkle, the carrier glows gold with a **trail of golden feathers** (visible at 16 tiles), Ransom Banner in the feed, an on-screen compass marker for *all players* pointing at the carrier. A deliberate **spotlight mechanic** — being the goose is being the ball. |
| **Counterplay** | ① Roots/nets/brambles trivially catch a walk-speed carrier (every slow hard-counters it — cheap *on purpose*; the skill is the thief's routing and body-blocking). ② **Bodyguard surfing:** the thief's team can knock-surf *the thief* along (impulses work) — a relay race; the counter-counter is killing the surfers, which their team wants anyway. A team-fight generator. ③ **Deny your own egg:** owners can smash their own egg for its flat value (sacrifice the bonus to prevent theft — a real decision every 45 s in a losing lane). ④ Hide your shrine? Shrines are always minimap-visible. That's the point. |

### 3.10 Cross-Chain Interaction Matrix (the "circulatory" view)

Chains *feed* each other at defined joints (each joint applies δ once, per GDL-1 rule 6):

| Chain ↓ feeds → | 1 Ley-Line | 2 Pyro | 3 Terraform | 4 Domino | 5 Piper | 6 Cryo-Net | 7 Ferment | 8 Goose |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1 Ley-Line** | — | arc heat +Fever | overcharged sprouts | — | arc noise pings aggro | — | **cooks Slurry** | energy zaps carrier |
| **2 Pyro** | Acid Rain = **wet primer** | — | Fever breeds mutants | burns Brambles | **bait wave director** | wet = freeze primer | Fever drops Volatile | — |
| **3 Terraform** | node sabotage | Brambles are fuel | — | saplings feed Overgrowth | corridors snare chase | roots carrier | **Bramble = Volatile source** | seeded escape routes |
| **4 Domino** | — | falling trees = local heat | instant-growth on Saplings | — | scattered foes re-aggro | poison primer | poison ticks (wet comes from Gaia mist) | — |
| **5 Piper** | noise masking (1 node) | — | — | boss smash fells trees | — | **net freezes boss = leash theft** | Brutes smash rigs | bosses chase the carrier |
| **6 Cryo-Net** | shatter energy → Solar | — | — | shatter = mini-domino | net the piper | — | freeze the chef mid-cook | **net the carrier** |
| **7 Ferment** | goop refuels Solar | spores +Fever | **sprouts Brambles** | — | — | goop = Wet primer | — | goop slows chasers |
| **8 Goose** | credits → TECH pips | credits → GROVE pips | — | — | — | credits → LAW pips | — | — |

**Design intent:** no chain is an island, but no two chains *require* each other. The matrix is upside (mastery), never gate (accessibility). A new player uses zero chains and still gets the 3-second surface promise; a master plays the matrix.

### 3.11 Decay summary (tuning table)

| Chain | δ (core, unified) | C1 self-feed | Time-decay side constants |
| :--- | :--- | :--- | :--- |
| 1 Ley-Line | 0.60 | 0.85 (energy→grid) | — |
| 2 Pyro | 0.60 | 0.85 (spore→fever) | — |
| 3 Terraform | 0.60 | — | flora generations hard-capped at depth 4 |
| 4 Domino | 0.60 | — | — |
| 5 Piper | 0.60 (aggro per 2 s window) | 0.85 (alarm sustain) | rubble 0.7×/10 s |
| 6 Cryo-Net | 0.60 | 0.85 (credits→nets) | credits hard-capped ~12/capacitor |
| 7 Ferment | 0.60 | — | biomass rot 1 unit/10 s |
| 8 Goose | 0.60 (per 15 s carry window) | — | egg 0.7×/30 s; bounty 0.5×/min |

---

## 4. The Secretly Competitive Layer

**Design intent — "the .io game that hides a fighting game."** Casual players (< 5 h) must never feel these systems: they see a cute Sprout, chop, plant, build, level, kill Lumberjacks, buy a skin; the HUD they know stays **pixel-identical** (G7). Competitive players (50+ h) discover a second game: an eco-chaining movement fighter with build orders, territory geometry, bounty economies, and an MMR-lite ladder that never sells power.

**One-sentence pitch:** *"Combo ranks in the corner, ley-lines in the ground, bounties on your head, and a match summary that tells you exactly why you lost."*

All multiplier math is anchored to existing sim constants (`XP_PLANT: 18`, `XP_HARVEST: 35`, `XP_KILL_SPROUT: 100`, `XP_KILL_LUMBERJACK: 65`, `XP_KILL_BULLDOZER: 400`, `KILL_XP_VICTIM_PROGRESS_FRACTION: 0.25`, 30 TPS) so this spec compiles against the real economy, not a fantasy one.

### 4.1 The Hidden Style Layer — Eco-Combo Rank (`D → C → B → A → S → SSS`)

#### 4.1.1 Style verbs

A **Style Verb** is any discrete, *deliberate* action with a skill-checking timing or aiming component. Passive income, standing in an aura, or holding `E` on the same tree twice does not count. The registry (extensible per class evolution):

| Tier | Verbs |
| :--- | :--- |
| **Harvest** | `Chop` (melee connect on tree/structure), `Crit-Chop`, `Mortar-Hit` (direct seed-mortar impact), `Domino` (collapse damaging ≥ 1 other entity) |
| **Move** | `Grove-Glide` (§1.4), `Knock-Surf` (riding an impulse > 2 tiles, §1.5), `Wall-Slam` (§2.3) |
| **Defend** | `Parry` (§2.2), `Slow-Cleanse` (Thorn-Skip, §1.6) |
| **Control** | `Snare-Catch` (enemy enters your Vine Snare), `Fever-Bait` (climate event triggers while ≥ 1 enemy is inside your local micro-climate zone) |
| **Payoff** | `Kill` (PvP or boss/Lumberjack elite), `Boss-Redirect` (boss pathing changes target due to your aggro action) |

#### 4.1.2 The 6-second chain window

- Landing a new verb starts/refreshs a **6.0 s** window (180 ticks). Generous for casual flow, tight enough that two Chops in passing don't accidentally rank you up.
- **Distinct-verb requirement:** repeats of the *same* verb extend the timer but **do not increase chain count** (they add a tiny `+0.02×` rhythm bonus, capped at `+0.1×`). This forces diversity of play, not spam.
- Chain length `N` = distinct verbs since the window opened:

```text
multiplier = 1.0 + 0.15 × N_distinct   (hard-capped at 3.0×)
rank = D (N=1) → C (2) → B (3) → A (4) → S (5) → SSS (6, all distinct)
```

| Rank | N | Multiplier | Threshold to *show* UI |
| :--- | :--- | :--- | :--- |
| D | 1 | 1.00× | never shown |
| C | 2 | 1.15× | never shown |
| B | 3 | 1.30× | **corner badge fades in** |
| A | 4 | 1.60× | badge + soft chime (WebAudio, 6 dB under SFX bus) |
| S | 5 | 2.20× | badge + thin emerald ring around the Sprout's feet |
| SSS | 6 | 3.00× | map-wide broadcast (§4.1.5) |

#### 4.1.3 What the multiplier applies to

- **XP** on kill/harvest/build/plant earned *while live* (server-authoritative, part of the 30 TPS snapshot — deterministic, anti-cheat-proof).
- **Carbon Credit ticks** granted during the window.
- **Not** applied to: Wood/Biomass drops (raw material stays flat — no infinite-resource engines), cosmetic drops, or Almanac feats (those must be earned "clean" for prestige integrity, Pillar 4).

#### 4.1.4 Casual-invisibility (UI spec)

- The combo badge lives at the **bottom-right corner** (`140×44 px` zone) — the only HUD quadrant with no existing element at 1280×720; zero bounding-box overlap with the 9 protected HUD elements in the playtest gate.
- Renders **nothing below B**. A new player can play 50 hours and never see it.
- At B: a small muted-wood corner badge — rank letter + `×1.30` + a hairline 6 s drain bar. No numbers fly off enemies, no screen flash, no audio until A.
- **Escape hatch:** "Style Meter: Full / Minimal / Off" in Options. Minimal shows only S+; Off is identical to sub-B. Protects streamers and accessibility (motion/ADHD) without hiding the mechanic from learners who want it.

#### 4.1.5 SSS — "LESHY'S AVATAR"

- Reaching SSS triggers a map-wide feed broadcast: `⚡ {Player} became Leshy's Avatar` — the self-endangering tell (Pillar 5).
- **Aura:** faint golden-emerald (particle pass on the Sprout sprite, ≤ 15% screen-space coverage, no bloom on low settings). Visible to all — a *beacon*, not a flex. Lasts until the chain breaks.
- **Bounty doubled** while SSS-active (§4.3) and bosses gain a `+25%` aggro pull. The Avatar is hunted the moment they ascend. Counterplay: bait an SSS player into over-extending into a Vine Snare (mid-chain, committed, speed-stacked).
- **Chain break:** window expiry, death, or being style-denied — a successful parry *against* the Avatar drops them one rank (parries are the anti-style weapon, mirroring fighting-game counter-hits).
- Feed spam protection: max 3 SSS broadcasts per player per match; multiplier mechanics run unbounded.

#### 4.1.6 Server-side determinism

The full verb chain (verb id, tick, actor) is computed in `crates/sim` as part of the authoritative tick — the client badge is a *projection* of server state, never client-declared. Chain state serializes into the existing snapshot struct (1 byte rank + 2 bytes chain timer); the golden determinism test and headless arena keep passing with chain logic active.

### 4.2 Territory Resonance & Ley-Line Geometry

**Thesis: *where*, not *how much*.** The 200×200 map with 750 trees has zero spatial tension. The cure is not more buildings — it is **geometric bonuses** that make `5` well-placed structures out-perform `25` scattered ones, readable on the minimap so fights concentrate at meaningful ground. Ley-lines are a *derived* layer: pure rules on existing entity placement — no new map generation, no new resource, fully deterministic.

#### 4.2.1 Resonance shapes (launch set)

| Shape | Buildings | Effect | Counterplay tell |
| :--- | :--- | :--- | :--- |
| **Solar Triangle** | 3 Solar Panels, vertices ≤ 18 tiles apart, near-equilateral (each angle ≥ 50°) | **Resonance Field:** interior tiles get `+60%` energy regen and `+1` overcharge stack on turrets; interiors glow faintly on the owner's screen only | Enemy sees a faint "wire" outline between panels within 12 tiles |
| **Killbox Choke** | Vine-Wall line + Cryo-Police + Poison-Tree within 6 tiles, covering a corridor ≤ 3 tiles wide | Slow-stack synergy: Cryo slow refreshes Vine snare; Poison DoT ×2 on snared targets; effective corridor DPS ≈ 2.4× sum of parts | Chokes are static and visible — mortars and Domino collapses crack them from range |
| **Grove Ring** | ≥ 6 trees of any stage in a ring ≤ 10 tiles across, containing a Shrine or Solar | Interior trees: `+1` growth-stage advance and `+20%` harvest crit chance; interior is a **camouflage zone** during Smog Haze / Gaia Bloom (Pillar 3) | Ring trees sway in a synchronized pattern — observant raiders spot it |
| **Mortar Spider Web** | 2+ Seed Mortars within 8 tiles | Volley sync: alternating fire creates walking sapling-sprout barriers (offensive terraforming) | Mortars have always-visible firing arcs |
| **Bastion Cross** | Eco-Turret at the center of a 4-wall cross | Turret gains `360°` arc but `−25%` range | Big, loud, invite for boss-baiting |

#### 4.2.2 Rules that keep geometry honest

1. **Overlap decay:** two intersecting Resonance Fields take the better one; effects never stack across the *same* shape. Multiplier-of-absurdity comes from chaining *different* shapes, not duplicating one.
2. **Exposed power nodes:** every field's *weakest* vertex is highlighted on the enemy minimap as a pulsing node — destroy that one building and the field collapses. Loud power (Pillar 5) creates dive targets instead of grind targets.
3. **Soft cap, not hard cap:** the 4th+ instance of any one shape gets `0.6×` effect (matching the unified chain decay) — spamming Solar Triangles plateaus; you must *diversify*.
4. **Anti-wall-fun rule:** no shape may fully enclose a spawn point or map-edge choke; the tile-occupancy index rejects the last placement with a diegetic "the forest refuses" shimmer.

#### 4.2.3 The minimap as competitive canvas

The 200×200 minimap gains an optional "Ley" overlay (toggle `L`, default ON above account level 15, OFF below — casual invisibility again):
- Your shapes: soft emerald fills.
- *Enemy* shapes: visible only when a node is inside your current viewport or you/a teammate damaged a vertex in the last 10 s. No free wall-hack intel; scouting is a verb.

**Why this fixes the diagnosis:** spatial tension (forests, chokes, triangles are worth fighting *over*); snowball damper (the leader's engine is legible and fragile — one weak vertex — so the mechanic that makes you strong paints the target on you); and it reuses the positional auras already latent in `config.rs` — a circulatory upgrade, not a new organ.

### 4.3 High-Stakes Bounties & Extraction Tension

#### 4.3.1 Death drops (the extraction economy)

On death, a Sprout drops as shiny ground loot (data-driven from existing entity inventory — no new persistence):

| Dropped | Kept |
| :--- | :--- |
| **30%** of carried Carbon Credits | Remaining 70% Carbon |
| **Active Relic** (Leshy's Curiosities, Pillar 4 — always drops, 1-slot) | — |
| **30%** of Wood & Biomass (glinting bundles, magnet radius 1.5 tiles, despawn 45 s) | Remaining 70% Wood/Biomass |
| — | **All 3×3 Tech Pips** — permanent for the match |
| — | Structures, planted trees, class evolution, XP/level |

**Rationale:** the diagnosis says death currently costs nothing (3 s respawn, zero drop); full loot-drop would be brutal for casual `.io` flow. The split: *tempo and pocket economy are at stake; the strategic build (pips, base, level) never resets.* A death is a raid opportunity for the killer and a setback, not an erase. Respawn stays fast (3 s) — the tension is the *loot on the ground*, not spectating.

- Bundles are FFA (anyone, including bots). If the victim returns within 45 s, their own bundles glow brighter to them (sentimental magnetism, 2.0-tile radius) — extraction-game run-back drama compressed into `.io` timescales.
- The Relic drop is the crucial theft loop: relics are the rule-benders, and killing their holder is the only way to take one. This is the engine of the bounty economy.

#### 4.3.2 "Koschei's Most Wanted" — dynamic bounty escalation

A single server-side bounty ledger (deterministic, in `crates/sim`), visible on the existing Bounty Board:

- **Bounty value accrues from heat, not kills alone.** Heat sources: killing the current top-3 leader or any SSS-active player (large); holding a **cursed relic** (per second carried); destroying an enemy Resonance node (medium); **Boss-Redirect** (large, delayed 10 s — the sabotage tell).
- **The pulse:** any player crossing a heat tier gets a minimap pulse — a slow crimson ripple from their last known position, every 3 s, *approximate* (± 6 tiles) so hunted players can juke and hunters must scout. Tell + counter-tell.
- **Tiers:** `Wanted (50 heat) → Hunted (150) → Koschei's Most Wanted (400)`. Most Wanted adds `+1` Lumberjack wave slot that paths to *you* (the world joins the manhunt — PvE as PvP pressure) and the bounty is claimable by anyone, bots included (Farmer/Raider AI gets a `bounty_priority` target override).
- **Claiming:** the killer receives the bounty in Carbon Credits × their live combo multiplier — chaining into a bounty kill is the S-rank money play. Dying to PvE while Most Wanted scatters the bounty to the ground as bundles — everyone converges.
- **Decay:** heat decays `−10%/min` idle. Bounty tiers **never affect stats, HP, or income** — only visibility and targeting. No player is stat-weakened for playing well or stat-boosted for losing (bounties are intel, not power).

#### 4.3.3 Extraction tension without an extraction mode

No "extract and leave" — `.io` lobbies are continuous. The tension is carried by three compressed loops:

1. **Micro-extraction (every 30–90 s):** "I'm carrying 300 Carbon + the Firebird Feather — bank it at my Grove Ring shrine (deposit = safe, converts to pips) or push for one more kill?" Shrines become bank/commit decision points — the real extraction decision, repeating.
2. **Bounty banking:** claiming a big bounty spikes *your* heat; spend immediately (tempo) or walk it home (risk).
3. **Relic hot-potato:** cursed relics escalate heat over time — holding the rule-bender is a countdown to being hunted, a built-in decay so no one sits on power.

### 4.4 Speed-Evolution & Build-Order Optimization (Competitive Openers)

Class evolution gates sit at levels 5/10/15; level 5 costs ≈ 900 XP cumulative — ~8 min at `1.0×` multiplier of casual play. The openers below accelerate via multiplier & resonance math to hit it in **~2:15**. That gap *is* the reward for mastery. Openers are *timing routes* meant to be discovered, shared, and countered.

#### 4.4.1 Opener A — *2:15 Level 5 Stalker Rush* (aggression)

- **0:00–0:30:** Sprint to the nearest dense wild-tree cluster (≥ 8 trees within 6 tiles — scout during spawn slide-in). **Crit-Chop rhythm:** tap `E` on the 0.5 s cooldown boundary aiming crits — `Chop → Crit-Chop` = 2 distinct verbs immediately.
- **0:30–1:00:** `Chop → Grove-Glide` between trees (buffered plant converts chop momentum into travel): the chain stays live while you reposition. First `B` badge ≈ 0:45. Bank 12 Wood.
- **1:00–1:45:** Place a **Vine Snare** on the contested cluster's exit (killbox-lite). Lumberjack wave spawns → `Chop → Knock-Surf` a Lumberjack into your snare → `Snare-Catch` → `Kill`: 4-verb chain, A-rank, `1.6×` on `XP_KILL_LUMBERJACK: 65` → 104 XP per jack.
- **1:45–2:15:** Two jack kills + harvest chain hits 900 XP → **Level 5 class evolution** before the first Brute wave.
- **Weakness:** zero base, zero pips, nothing banked. A single snare reversal or an early parry-capable player deletes you — and you drop 30% Wood + your relic at 2:15. High risk, high tempo.

#### 4.4.2 Opener B — *Eco-Turtle Ley-Line* (economy/positioning)

- **0:00–1:30:** Walk (energy conservation) to a pre-scouted triple-point: a map choke near a wild forest with equilateral-eligible flat ground. Plant a 6-tree ring first (Grove Ring: crit harvest +20%), chop inside it.
- **1:30–3:00:** Triangle the 3 Solars (Resonance Field: +60% energy) → overcharged Eco-Turret at the field's *strong* vertex; hide the weak vertex inside the Grove Ring camouflage.
- **3:00–5:00:** First **GROVE pip**, bank Carbon at the shrine every 60 s, let Gaia Bloom mutate the ring, and spike local Fever to bait the 5:00 Bulldozer Mech *toward the choke you've killboxed* — `Boss-Redirect`, big heat, but the Mech dies in your killbox → `XP_KILL_BULLDOZER: 400 × multiplier`.
- **5:00–8:00:** Level 10 mid-evolution with 5+ pips. Convert economy lead into LAW-branch bounty hunting (resonance intel makes you the best tracker on the map).
- **Weakness:** loses tempo races to Stalker Rushers (they hit Level 5 at 2:15 while you're Level 3); relies on opponents not mortar-sniping the exposed Solar vertex.

#### 4.4.3 Opener C — *Fever-Surfing Raider* (climate gamble, Pillar 3 hybrid)

- **0:00–2:00:** Minimal econ: chop only what's needed for 1 Seed Mortar + 1 Solar. Spend the early game **deliberately spiking local Fever** (harvest-burning, boss-baiting) to force an early Smog Haze / Acid Rain.
- **2:00–4:00:** During the event: Grove Ring *camouflage* on your cluster — invisible to casuals; `Fever-Bait` (enemy inside your fever zone when the event triggers) is a distinct verb. Acid Rain slows everyone *but* you (Dash slow-cleanse) → your effective speed advantage is `1.5×` the lobby's for the 20 s window. Raid 2–3 farms with `Mortar-Hit → Domino` chains (A/S rank with only 4 verb types — the budget SSS).
- **4:00+:** Spend stolen Carbon on TECH pips; pivot to Bastion Cross + bounty claiming.
- **Weakness:** the gamble — if the climate event rolls late or rolls Cool instead, you've banked nothing and are the *least* equipped player at 4:00. Deep thermostat mastery is a prerequisite; highest-skill, highest-variance opener.

#### 4.4.4 The RPS mind-game

| | Stalker | Turtle | Raider |
| :--- | :--- | :--- | :--- |
| **Stalker** | — | *loses late, wins early: dive the weak Solar vertex* | *snare-bait the speed-demon (Vine counter to composed 543 u/s)* |
| **Turtle** | out-scales; must survive to 8:00 | — | *killbox the camouflaged raider's known cluster; resonance intel reveals Fever farms* |
| **Raider** | melts the unguarded Turtle economy | countered by prepared geometry | — |

No dominant opener: each has a prepared counter that punishes the *predictable* version — the skill is timing your pivot between openers mid-match (curing the Diagnosis's "no mid-match pivot").

#### 4.4.5 Speed-Evolution pressure valve

To keep sub-2:30 evolutions from trivially snowballing: early evolution (before 4:00) grants the class's **abilities** but delays its **stat upgrades** until 4:00 — "juvenile morph." Rushers get tools, not raw power; the turtle's late evolution arrives fully formed. Tempo vs completeness, always a trade.

### 4.5 Post-Match Mastery Telemetry & Skill Rating (MMR-lite)

#### 4.5.1 Philosophy

- **Non-P2W, hard line:** MMR and badges derive *only* from in-match telemetry. No purchasable affects rating. Cosmetics are Almanac-feat-gated (Pillar 4) and orthogonal.
- **Rating is for match quality, not flexing:** hidden number, visible *band* only.

#### 4.5.2 The rating: `Grove Rank` (MMR-lite)

Per-match performance score (not just win/kill — that would reward snowball stomping):

```text
match_score =
    0.25 × placement_percentile
  + 0.20 × (peak_combo_rank / SSS)
  + 0.20 × carbon_efficiency      (credits earned per minute, normalized vs lobby)
  + 0.15 × territory_score        (resonance fields held at match end, decay-weighted)
  + 0.10 × objective_score        (bosses redirected/deflected, bounties claimed)
  + 0.10 × survival_integrity     (deaths weighted vs time alive & heat carried)
```

Grove Rank bands (hidden Elo, visible band): **Seedling → Sapling → Young Grove → Ancient Grove → Leshy's Chosen → Leshy's Avatar (top 0.5%)**. Bands gate *nothing* except a queue-weighting preference for similar bands (24-player lobbies make soft matchmaking viable) and band-frame cosmetics at band *exit* only (a reward for the climb, not for holding). Visible to the ladder-curious: band + trend arrow on the profile modal — never the raw number (tilt-prevention, smurf-math discouragement).

#### 4.5.3 Match-summary stats (the "why you lost" screen)

The end-of-match summary gains a **Mastery tab** (post-match only — zero in-match HUD cost):

| Stat | Definition | What it teaches |
| :--- | :--- | :--- |
| **Peak Flow Speed** | Highest chain multiplier sustained for ≥ 3 s | Your movement/verb rhythm ceiling |
| **Longest Chain** | Max distinct-verb chain (e.g. `Chop→Glide→Parry→Mortar→Domino→Kill`) with a replayable 6 s clip scrubber | *Exactly* which verb broke your chain — the single best teaching tool in the game |
| **Carbon Swung** | Total Carbon earned × lost via drops/bounties claimed against you | Extraction discipline |
| **Relics Stolen** | Relics taken from player kills (not ground spawns) | Aggression efficiency |
| **Bosses Redirected** | Boss pathing changes caused by your actions | Systemic play, not just dueling |
| **Resonance Map** | Heatmap of where your structures *were* when resonance was active vs. collapsed | Geometry quality, not quantity |

Each stat is shown with a lobby-percentile bar ("Longest Chain: 4 — better than 71% of this lobby"). Every loss comes with a labeled, actionable gap.

#### 4.5.4 Competitive badges (all telemetry-earned, zero store presence)

- **Chain Weaver** — one SSS chain in a match (wooden → gilded variants at 10 / 100 / 1000 total).
- **Geometer** — held 3 simultaneous resonance shapes for 60 s.
- **Koschei's Bane** — claimed a Most Wanted bounty.
- **Thermostat** — triggered 3 deliberate climate events in one match.
- **Clean Hands** — top-3 placement with zero player kills (turtle prestige: the pacifist route is real).

Badges display as small corner sigils on the end screen and profile only — never in-match (casual-invisibility invariant holds to the last frame).

#### 4.5.5 Anti-abuse notes

- Chain/verb detection is server-side (§4.1.6); the client can't fabricate telemetry.
- Bots count toward verb *practice* but grant reduced percentile weight — padding chains on AI farms won't rank you vs the human quartile.
- All telemetry flows through the existing deterministic snapshot pipeline → SQLite (`profiles`) post-match; no new trust boundary, no new anti-cheat surface.

---

### 4.6 Power Core Drops — supplemental, as-built

**Status: shipped.** Boss-faction specialists — the **Shield-Harvester** and **Pyro-Sawyer** (`EntityKind::{PyroSawyer, ShieldHarvester}`, `04` §2.4) — drop timed `PowerCore` ground pickups at their death spot (`EntityBody::PowerCore { kind, ttl }`, `power_cores_live` budget; every Sim-state kind is rolled deterministically):

| Core | Pickup effect (world units per `crates/sim/src/step.rs`) | Render tell (`renderer.js` `CORE_STYLE`) |
| :--- | :--- | :--- |
| **Overdrive** | `overdrive_secs = OVERDRIVE_DURATION_SECS (8.0 s)` — +35% attack rate on melee & ability cooldowns; the golden racing-chevron aura `_overdriveAura` follows the buffed Sprout | gold orb |
| **ShieldCell** | `shield = (shield + 80).min(160)` | cyan orb |
| **TeslaCharge** | `+50 Energy` (capped 100) **and resets** `secondary_cooldown`, `ability_cooldown`, and all 5 hotbar cooldowns to 0 | violet orb |

**Frame rules:** `POWER_CORE_TTL_SECS = 25.0` despawn (bounded — no hoarding), `POWER_CORE_PICKUP_RADIUS = 42.0` collect radius (walk-over, no channel — **contestable** by proximity), ground-anchored (never direct-to-inventory), `EntityKind::PowerCore(k)` is a *neutral* pickup — not Lumberjack-faction, not a boss, not a structure (`test_power_core_and_secondary_power_variants` asserts the faction semantics). This is the bounded, contestable boss-fight → buff loop that makes specialist skirmishes self-funding (Pillar 5 / R6 loud-power: the golden Overdrive aura is a visible tell). The HUD pill under the XP bar (`hud.js`) reads `SelfHudState.overdrive_secs_remaining`.

---

## 5. Balance Guardrails, Anti-Snowball Valves & the 10 Sim Acceptance Tests

### 5.1 TTK targets

Definition: time from first damage application to death, class-tier parity, no healing, both players acting.

| Duel shape | Target TTK | Math |
| :--- | :--- | :--- |
| Even duel, both mashing melee | **3.0–5.5 s** | Tier-1 Sproutling vs Sproutling, 100 HP, melee 40 @ 0.5 s: 3 clean hits = 1.5 s bare — too fast. **Floor guard: sprout-vs-sprout melee damage ×0.7** (28/hit → 4 hits = 2.0 s + whiff/kite real-time ≈ 3.0–4.0 s). The 0.7 multiplier applies *only* to sprout-vs-sprout melee, never PvE. |
| Even duel, full combo-chain punish (slow → shatter → slam → 2 hits) | **1.5 s minimum, hard floor** | Chain budget 2.06× ≈ 82 burst + 28×2 follow-up = 138 > 100 HP → one-punch. Floor guards: any single chain's total damage to one target ≤ **85% of target max HP** (`CHAIN_BURST_CAP_FRAC = 0.85`); follow-up hits after 0.5 s of rooted helplessness are 0.6× (§1.7). No death inside 1.5 s without three separate player-authored decisions landing. |
| Tier mismatch (Gaia Titan 380 HP vs Sproutling 40 dmg) | 9.5 s bare / ~5 s realistic | Mismatch is *supposed* to be survivable-but-doomed; the Sproutling's escape tools (dash, Thorn-Skip) are the intended answer, not the HP bar. |
| Turret focus (Eco-Turret 25 dmg @ 0.8 s) on Sproutling | 3.2 s solo / structure arcs | Structures add pressure, never solo-kill a moving player: turret projectile 1100 u/s vs player ≤ 640 → dodgeable at range; aim-locked pre-shot with a 0.25 s visible charge tell. |

**Why 3.0–5.5 s and a 1.5 s floor:** at 30 TPS with 180–320 u/s movement and a 0.5 s melee cooldown, 3.0 s ≈ 6 swing windows — enough for 2 dodges, 1 counter-trade and a dash; 5.5 s admits one full ability rotation (cooldowns 6–15 s mean *one* ability per short duel — abilities are openers/enders, not spammable). The 1.5 s combo floor exists so every death contains at least one *recognizable mistake* (ate the slow, ignored the tell, stood in the trap bin) — instant death with no counterplay is the #1 anti-frustration violation in `.io` postmortems.

### 5.2 Starting resources — from abundance to choice

Current: `HUMAN_START_WOOD = 120, HUMAN_START_BIOMASS = 40`. **Target: 40 / 20.**

| Resource | Current | Target | Why |
| :--- | :--- | :--- | :--- |
| Start Wood | 120 | **40** | Exactly one Police Station (50 — affordable after 1 chop) *or* two turrets-plus-wall *or* a 20-sapling grove. 40 admits ~3 meaningfully different opening builds; 120 admits all of them simultaneously (Diagnosis §1.5). |
| Start Biomass | 40 | **20** | One Solar Panel (25 — affordable after one overgrowth harvest at 15 biomass) or two walls' worth — not both. Biomass is also a movement budget via sprint's 12 Energy/s drain. |

Sapling cost stays `2` wood for on-par players (a 40-wood opener = 20 saplings is a legitimate all-in economy build). The underdog price of `1` (§5.6) never applies at match start: the median gate needs 10 s + non-trivial spread before its first evaluation, and underdog pricing is additionally suppressed for the first 30 s.

**Opening decision table (t = 0–45 s):**

| Build order | Cost from 40/20 | Power spike | Vulnerable window |
| :--- | :--- | :--- | :--- |
| Rush Turret (70 wood) | 30 short → ~9 wild chops | area denial @ ~75 s | 0–75 s, no walls, no sprint reserve |
| Rush Station (50 wood) | 10 short → 2 chops | officer body @ ~20 s | officer is 100 HP bait vs first Brute @ 2:00 |
| 20-Sapling grove | 40/0 | Young-tree income @ 6 s cycles | 0–6 s pure planting; Raider bots read groves as beacons |
| Solar + walls (25 + 10 wood, 10 + 8 bio) | 40/18 | Ley-line speed, 2 chokes | near-zero offense; map presence only |

Each row spikes at a different timestamp — the 40-wood opener is a rock-paper-scissors clock, which is what "early choices matter" means operationally.

### 5.3 Sapling & harvest pacing

| Stage | Grow time | Chop yield (wood/bio) | Chops to fell (`tree_dmg = max(3×melee, 55)`; Sproutling melee 40 → 120) | Net wood/min, self-planted loop |
| :--- | :--- | :--- | :--- | :--- |
| Sapling | 6.0 s (3.5 s GROVE p1) | 2 / 0 | 1 | (2−2)/6 s = 0 (lossless probe) |
| Young | → 14.0 s age | 6 / 1 | 2 | (6−2)/14 s ≈ 17/min |
| Mature | 14 s+ | 12 / 4 | 3 | (12−2)/14 s ≈ 43/min |
| Ancient | — | 35 / 12 | 9 | endgame engine |

Pacing targets (asserted in the headless arena test): wood/min at minute 2 (pure PvE opener) **≥ 35** (fixing the Diagnosis's "no passive income" while keeping the 6 s loop). Wild-tree contest: 750 trees / 24 players, but Young+ trees cluster in 6 hotzones — leaving your zone costs ≥ 15 tiles ≈ 5.4 s at walk. **The 6.0 s sapling wait and the 5.4 s travel time are the same number on purpose:** planting at home vs roving for richer wild trees is time-neutral, so the choice is *risk*, not *clock*.

### 5.4 Guardrail constants summary

| Guardrail | Value | Purpose |
| :--- | :--- | :--- |
| `CHAIN_DECAY` / depth / ceiling | `0.6` / `4` / `2.0625×` | no infinite engines (GDL-1) |
| `CHAIN_BURST_CAP_FRAC` | `0.85` | one chain never one-punches |
| Sprout-vs-sprout melee | `×0.7` | even-duel TTK floor 3.0 s |
| Combo-kill floor | `1.5 s` | every death contains a mistake |
| Soft cap / slope / asymptote | `480 / 0.25 / 640` | speed-stacking bounded |
| Damage-while-rooted (past 0.5 s) | `0.6×` | ambush rewarded, execution decays |
| Root immunity timer | `1.5×` root duration, min 1.5 s | no perma-CC |
| Underdog credit multiplier | `1.35×`, zero combat stats | comeback is tempo, never stat-check |
| Pip costs | `40/80/140` (780 full branch), never time-scaled | exact purchase planning |

### 5.5 Anti-snowball & anti-stalemate valves

**Every strong passive has a bill: shrine → pulse; mega-structures → upkeep; speed engines → traps; eco-turtling → drills. Nothing in the game is free forever.** That sentence is Pillar 5's acceptance test.

#### 5.5.1 Structure biomass upkeep — abandoned mega-bases dissolve

Territory is defined by *active presence*: a structure is **upkept** while its owner (or owner's ally-turret aura) is within `TERRITORY_RADIUS = 12 tiles`, else **fading**:

```text
upkeep decay per second, while fading:
    f_hp  = current_hp / max_hp                    (0..1)
    decay = 1 + 4 × (1 − f_hp)                     HP/s lost
    biomass debt = decay × 0.25                    drawn from owner if online, else accrues
When debt accrues (owner offline / broke) for > 20 s: decay doubles (bases don't linger as free walls)

Half-life targets:
    Vine Wall (450 HP): full-HP abandoned → 50% in ≈ 5.2 min  (nuisance, not wall)
    Turret    (350 HP): damaged (50%)  → 50% in ≈ 2.5 min    (raided bases scar fast)
    Shrine    (850 HP): upkeep decay × 0.5 (slower, but pulses — §5.5.2)
```

**Why a half-life and not a flat timer:** flat "abandoned 60 s → delete" punishes roaming playstyles with cliff-edge loss. Exponential decay lets a raider chip a fading base for value, lets a returning owner save it (presence instantly restores decay to 0), and guarantees an untouched abandoned mega-base is below 10% HP in < 15 min — **no structure survives a match it didn't defend.** Anti-frustration guards: decay never fires within the first 30 s after placement, and never on Saplings/Young trees (trees are the carbon economy, not fortifications; they already have natural stage rules).

#### 5.5.2 Golden Eco-Shrine Vulnerability Pulse — 10 s every 90 s

The turtling leader's shrine (`850 HP`, `SHRINE_CREDITS_PER_SEC = 2.0` — the strongest passive in the game) becomes **raidable by law**:

```text
pulse cycle:  80 s shielded (armor ×3) → 10 s VULNERABLE (armor ×1, +50% damage taken)
              telegraphed to ALL players 5 s ahead (visible "raid window" HUD badge)
```

| Attacker DPS on shrine | Shielded (×3 armor) | Vulnerable pulse (×1, +50% dmg) |
| :--- | :--- | :--- |
| Single raider ~50 DPS | ~51 s — impossible in window | 850 / 75 ≈ **11.3 s — nearly one full pulse** |
| Two-player raid ~110 DPS | ~23 s | 850 / 165 ≈ **5.2 s — one comfortable pulse** |
| Full engine chain (~150 DPS @ 2.06× budget) | ~17 s | **3.8 s — one pulse with margin** |

Encoded intent: a *solo* raider cannot one-pulse a full-HP shrine (minimum 2 pulses → the defender gets 90 s to react to the first pulse's damage); a *duo* one-pulses it; a mastered *engine* one-pulses it with margin. Turtle value is real (2 credits/s = 180 credits/pulse-cycle shielded), but every 90 s the leader must *show up* — the telegraph makes "AFK-farming while leading" a strategic choice with a known, announced bill. Anti-frustration rider: announced 5 s early to both sides; defenders within 12 tiles get a `+15%` repair aura during the pulse (home-field advantage, but only with bodies present — reinforcing §5.5.1's "territory = presence").

#### 5.5.3 Carbon Inertia Escalation — Koschei's Guild drills deeper

Stalemate detector (every 5 s, hysteresis `±0.15`):

```text
stalemate(t) := global_temperature ≤ 16.0°C   (Cool/Gaia band held)
             for a continuous STALEMATE_GRACE = 90 s

While stalemate holds past grace, the Lumberjack director's base emission injection escalates:
    drill_bonus(t) = 0.5 + 0.5 × floor(elapsed_stalemate / 60 s)   [Carbon/s]
```

| Continuous stalemate | Extra base emissions | Effect |
| :--- | :--- | :--- |
| 0–90 s (grace) | 0 | peaceful eco-farm window, by design |
| 90–150 s | +0.5/s | ≈ 150 s to Smog band (from 16.0°C, α = 0.04 temp-lag) |
| 150–210 s | +1.0/s | ≈ 75 s to next threshold |
| 210 s+ | +1.5/s, +0.5/s per further minute | boss waves on calendar compression; Acid Rain corrosion hits the turtlers' own walls (upkeep decays *faster* under Acid Rain — stacking valves, not competing ones) |

**Why grace = 90 s:** it equals exactly one shrine pulse cycle — a leader gets *one* full defensive decision-cycle of peaceful farming before the world starts asking questions. Both valves share the same clock so raid pressure and climate pressure arrive *together*, forcing the endgame rather than dribbling it. Escalation resets fully the moment temperature exits the Cool band (same hysteresis — no thrash), and is *global and announced* (Koschei's drill visual on the world map): a pressure valve with a visible villain, not a silent difficulty knob.

#### 5.5.4 Underdog comeback math

Median gate (every 10 s, over living players):

```text
underdog_i := (xp_i < median_xp) OR (credits_i < median_credits)

If underdog_i:
    carbon_credit_gain ×= 1.35            (+35%)
    sapling_cost = 1 wood                 (from 2)
    sapling_growth ×= 0.85                (growth spurt, 5.1 s vs 6.0 s)
Else: full price.
```

| Player state | Credit income vs leader | Effective wood/min (own-planted Young-tree loop) |
| :--- | :--- | :--- |
| Leader (above both medians) | 1.00× | net +4 wood per 6 s cycle ≈ 40/min |
| Underdog (below both) | **1.35×** | cost 1 → net +5/cycle × 0.85 growth ≈ **59/min** (+47% tempo) |
| Ping-pong player | gated per 10 s check, no banking | smoothing prevents flip-farm exploits |

**Why 35% and not 50%:** the pip curve (40/80/140, 780 full branch) means +35% closes the *pacing* gap (a full GROVE branch in 100 s of underdog time vs 135 s of leader time) without closing the *power* gap — the leader keeps their pips; the underdog keeps a plausible clock. Larger multipliers create "intentional losing" strategies (the classic `.io` degenerate loop); 1.35× never makes losing better than winning, only *recoverable*. **Hard rule:** underdog status grants zero combat stats. Comeback is tempo, never stat-check — the anti-frustration mirror of §1.7: punishment scales with *recklessness*, help scales with *tempo*, neither touches the hit-math.

### 5.6 Economy pacing summary (per-minute targets)

| Minute | Median wood/min | Median credits/min | Expected level (xp curve `120·n^1.65`) | Climate state |
| :--- | :--- | :--- | :--- | :--- |
| 1 | 35 | 15 | 2–3 | pristine |
| 3 | 55 | 60 | 5 (first evolution gate) | first event window |
| 6 | 70 | 140 (one pip bought: 40) | 8–10 (second gate) | Cool/Gaia stalemate clock likely armed |
| 10 | 80 | 260 (GROVE 2 / LAW 1-2) | 12–15 (third gate) | escalation forcing boss cadence |
| 15 (endgame) | 90 | 400+ (full branch 780 contested) | 15–20 | Acid/Catastrophe pressure; shrine pulses decide the leader |

Anti-frustration riders across the economy: **no death spiral** (drops tempo/loot, never pips or level — respawning behind is comeback-math territory, not deletion); **hard spend floor** (pip costs never time-scale); **every strong passive has a bill** (§5.5).

### 5.7 Unified decay taxonomy (one spelling per concept)

| Concept class | Constant | Where |
| :--- | :--- | :--- |
| **Chain hop decay** (event→event transfer) | `δ = 0.6`, depth ≤ 4, ceiling 2.0625 | all 8 chains, impulses, procs (§3.1) |
| **Self-feed corollary** | `δ_env = 0.85` per full refuel cycle | C1 sites: Chains 1/2/5/6 (§3.11) |
| **Time decay (perishability)** | rubble 0.7×/10 s; egg 0.7×/30 s; bounty 0.5×/min; biomass rot 1 unit/10 s | never interacts with `CHAIN_DECAY` |
| **Friction (momentum channel)** | `0.78` base; `0.89` surf tail; `0.90` recoil-glide/Thorn-Skip tail; `0.61` Cryo-Net; `0.5` stun skid | §1.2, §1.5, §1.6, §1.8 |
| **Aggro persistence** | `0.6` retained per 2 s quiet window | Chain 5 (§3.6) |
| **Carry accrual** | `0.6` retained per 15 s carry window | Chain 8 (§3.9) |

### 5.8 Simulation, netcode & determinism notes

- All windows are **tick-counted integers**; the client renders at 60 FPS from snapshots and *predicts* only Layer-1 input motion (existing interpolation contract). The momentum channel is server-authoritative — the client shows streaks/trails from snapshot velocity deltas, never simulating them.
- All §1–§2 constants live in `config.rs` as `pub const` (single source of truth for client HUD scaling and the playtest-gate speed-drift check — `WALK/SPRINT` remain `180/320` untouched, preserving the `[NETCODE_BUG]` gate).
- Fixed tick-boundary ordering in `step.rs`: (1) impulse grants → (2) momentum decay + input brake + caps → (3) movement + collision (Wall-Slam detection) → (4) projectile flight + parry check → (5) ability/melee resolution → (6) chain ledger roll/decay → (7) verb/style + Flow evaluation. Documented here so the golden determinism test stays green.
- `WaveDirector::observe_count` is never touched by chain aggro pings (G8/C2) — pings are targeting hints only, preserving the `[SIM_BUG]` gate.
- Snapshot protocol additions: combo rank (1 byte) + chain timer (2 bytes) per Sprout; verb event feed server→client only for the local player + SSS broadcasts.
- Playtest-gate HUD audit: the new bottom-right corner badge zone must have zero overlap with the 9 protected elements at 1280×720, and sub-B rendering must be fully empty.

### 5.9 The 10 Sim Acceptance Tests (Loop 2 gate — port to `crates/sim/src/tests.rs`)

1. **`chain_budget`** — a scripted perfect 5-link chain deals `≤ 2.0625 ×` entry damage and `≤ 0.85 ×` any single target's max HP; `depth > 4` hits deal zero damage and roll zero procs (positional/structural effects still apply); `(chain_id, depth, tag)` dedup prevents double-procs; `source_id == target_id` procs are dropped.
2. **`momentum_law`** — for randomized impulse stacks: momentum channel `≤ 480.0`, composed `|v_total| ≤ 640.1`, slope `d(v)/d(raw) ≤ 0.25 + ε` above `C`; a single impulse decays to `< 5%` within 0.5 s and its total drift is within ±10% of the legacy 19.2 u; recoil alone from rest never exceeds `120 u/s` (recoil-glide cannot bootstrap).
3. **`surf_timing`** — surf boost (`×1.25`, friction `0.89`, 9-tick tail) applies only when input is within ±60° on the impulse tick; a dash into the surf tail refunds exactly 10 Energy; aligned sprint + surf composes through `clamp_soft` (laser case: `732 → 543`).
4. **`thorn_skip_consumes_slow`** — dashing while slowed clears and converts the slow (`+25% × SPRINT_SPEED × remaining fraction`, 18-tick tail, friction `0.90`); the slow cannot be re-broken (8-tick lockout); self-inflicted slows convert at `0.5×`.
5. **`trap_bins`** — for each bin (260–320 / 320–480 / > 480), scripted entry speeds produce exactly the table's slow/root durations + momentum zeroing; `< 260` never triggers; the root-immunity timer downgrades a second root to a bin-lower slow.
6. **`wall_slam_credit`** — impacts `< 240 u/s` never slam; at threshold and cap, damage = `(v/480) × 55` (28…55); 15-tick stun with friction `0.5`; slammer credit within the 30-tick window and ±90° direction requirement; walls take 25% back; Bulldozer Mech reflects `0.6 ×` impulse; dashing/GaiaTitan Sprouts are immune.
7. **`domino_chain_bound`** — a felled Mature/Ancient/Golden trunk with an aimed (±30°) fall line creates the 3-tile / 9-tick crush with `60/90/120` damage and `300 u/s` knockback; tree-to-tree domino and wall-shatter hops decay `×0.6` per hop and terminate at depth 4; own structures take 25%; a dominoed trunk drops 50% wood; a ranged final hit yields a random fall direction.
8. **`combat_windows_deterministic`** — Perfect Bloom applies `×1.5` only within the 6-tick release window (50% Energy refund on Perfect); an `E`-tap parry within the 5-tick window and ±45° arc flips `Projectile::owner` and reflects velocity `×1.25`, resolved at the projectile's collision tick before damage; replays/determinism hashes are stable with chain, verb, and Flow logic active (golden determinism test stays green).
9. **`snowball_valves`** — an abandoned full-HP wall reaches ≤ 50% in `300 ± 20 s`; a defended one never decays; no decay within the first 30 s; a solo 50-DPS attacker cannot take a full-HP shrine below 50% in one 10 s pulse while a 110-DPS duo can; temperature held ≤ 16.0°C for 200 s produces drill emissions `= 0.5 + 0.5 × floor(110/60) = 1.0/s`; underdog credit multiplier ∈ `[1.0, 1.35]` with zero combat-stat differences; human spawn resources are exactly `40/20` and the first 30 s apply no underdog pricing.
10. **`ttk_floor`** — a scripted full combo-chain on a rooted target cannot kill before 1.5 s (chain burst ≤ 85% max HP + 0.6× post-0.5 s rooted damage discount); an even sprout-vs-sprout melee duel (×0.7 multiplier) TTK ≥ 3.0 s.

---

## Appendix A — Unified Tuning Ledger (single source of truth for the balance critic)

| Value | Set here | Rationale |
| :--- | :--- | :--- |
| Momentum friction | `0.78`/tick | 93 ms half-life: recoverable but visible slide |
| Momentum channel cap | `480 u/s` | 1.5× sprint; reachable only via Layer 3 |
| Soft-cap onset / slope / asymptote | `480 / 0.25 / 640` | speed-stacking bounded; projectiles always outrun players |
| Input brake | `0.85`/tick against momentum | precise landing for the skilled |
| Surf window / boost / tail | 1 tick (33 ms) / `×1.25` / friction `0.89`, 9 ticks | hard-execution ceiling, humanly learnable |
| Mortar / dart recoil | `60` / `25` (→ `120` / `50` sustained) | sub-threshold alone; sustains engines |
| Rocket-Gap carry | `0.35 ×` dash impulse | ~3.5-tile gap max |
| Wall-Slam threshold / damage / stun | `240 u/s` / `(v/480)×55` / 15 ticks | below accidental bumps, above aimed slams; ≤ melee+thorn sum |
| Grove-Glide buffer / streak bonus | 6 ticks (200 ms) / `+30 u/s`, 6 ticks, chain-class | genre-standard buffer; small decaying bonus |
| Thorn-Skip | `+25% × sprint`, 18-tick tail, friction `0.90` | one answer per slow, 8-tick lockout |
| Flow threshold / reward | 3 techs / 90 ticks, floor `260 u/s` / `+15%` chop (cd `0.5 → 0.425 s`) | 3 s chain, generous but fragile; speed-agnostic reward |
| Perfect Bloom | 6-tick window, `×1.5`, 50% Energy refund | rhythm, not stat |
| Parry | 5-tick window, `±45°`, `×1.25` speed, 8-tick lockout | dueling tool, beaten point-blank |
| Domino | 36-tick telegraph, 3 tiles / 9 ticks, `60/90/120`, `0.6` chain | set-piece; 50% wood cost |
| Trap bins | `<260` pass / clip 1.0 s / snare 1.2 s+ / shatter 1.8 s | punishment scales with speed; Flow-floor mirror |
| Vine Snare | invisible, ≥ 260 trigger, binned roots, 12-tick arm, 45 s life, max 2 | counter-knowledge, not counter-luck |
| Cryo-Net | `0.40` slow 75 ticks, friction `0.61`, Mech root 1.0 s, cd 6 s | outlasts one skip; two nets lock |
| Chain law | `δ = 0.6`, depth 4, ceiling `2.0625`, burst cap `0.85`, self-feed `0.85` | bounded engines, arithmetic not nerfs |
| Style ranks | `1.0 + 0.15×N` cap `3.0×`; 6 s window; distinct verbs only | diversity of play, not spam |
| Death drops | 30% wood/bio, 30% credits, relic always; pips/level kept | tempo at stake, strategy never resets |
| Bounty tiers | 50 / 150 / 400 heat; `−10%/min` decay; zero stat effects | intel, not power |
| Start resources | `40` wood / `20` biomass | ~3 viable opening builds |
| Underdog | `1.35×` credits, 1-wood saplings, `0.85×` growth, zero combat stats | recoverable, never preferable |
| Shrine pulse | 80 s shielded (×3) / 10 s vulnerable (×1, +50% dmg), 5 s telegraph | the leader must show up |
| Stalemate drill | grace 90 s, then `0.5 + 0.5 × floor(min/60)` Carbon/s | endgame forcing, visible villain |

## Appendix B — Open questions escalated to Loop 3/5 (flagged, not decided here)

1. Client particle budget for Flow trails & surf streaks (Loop 4/5 juice spec — proposed `< 30` particles/player, pooled).
2. Whether Flow State's emerald trail appears on the shared minimap (proposed: yes, 2 s tail) — PvP intel vs. privacy of mastery; balance critic in Loop 5.
3. Bot AI adoption: which layers Farmer/Raider/Eco-Guardian bots should visibly *use* (proposed: Raider uses Layers 2–3 at reduced skill so the tech is *teachable by watching*).
4. Exact verb→input mapping per class evolution (needs the movement stack's final per-class constants).
5. Cursed-relic heat rates (needs the Loop 3 relic list).
6. Opener timings need post-implementation playtest recalibration against real XP curves.
7. Whether Wet stacks from Gaia Bloom mist (Chain 1 hop 3 primer) apply globally during Bloom or only in the 8-tile aura (leaning: aura-only — keeps Bloom a positive event for its owner).
8. Chain 8's encumbrance bans dash — is knock-surf-by-ally too strong? (leaning: keep; it costs two players and is counterable by killing the surfer).
9. Does Chain 2's local micro-climate (±4°C overlay) need its own minimap heat layer, or is the vignette enough? (leaning: vignette + minimap heat blob only when |Δ| ≥ 2°C, to preserve sneaky pyro play).
