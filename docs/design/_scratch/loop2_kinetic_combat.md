# Loop 2 — Kinetic Combat & the 5-Layer Movement Stack ("Sprout Flow") Tech Specification

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Author:** Senior Combat & Movement Systems Designer
**Status:** Design specification (Loop 2) — feeds `02-CHAIN-MECHANICS-AND-MASTERY.md`
**Inputs:** `docs/design/01-DIAGNOSIS-AND-PILLARS.md` §2–§3, `crates/sim/src/{combat.rs, step.rs, entities.rs, config.rs}`
**Simulation facts used throughout:** 30 TPS (`DT = 1/30 s`), tile = `64.0 u`, walk `180 u/s`, sprint `320 u/s`, dash impulse `540 u/s` over 10 ticks (`0.35 s`), legacy knockback `96 u` (1.5 tiles) over 6 ticks (`200 ms`), melee cooldown `0.5 s`.

---

## 0. Design Goals & Hard Invariants

| # | Invariant | Rationale |
|---|---|---|
| G1 | **One momentum law for everything.** Knockback, dash, recoil, and wind are all instances of a single additive impulse channel with friction decay. | Pillar 1 "Physics Lawyer": tech must be *learnable as physics*, not memorized as exceptions. |
| G2 | **Determinism preserved.** All timings below are integer tick counts. No wall-clock, no client authority. Server (`crates/sim`) is the only authority. | Hard Gate 2 golden determinism test. |
| G3 | **Every tech has a visible tell and a lethal counter.** Each of the 5 layers names its counter in §5. | Pillar 5 "Anti-Snowball & Counter-Knowledge". |
| G4 | **Speed cap = `480 u/s`** for all player-driven momentum beyond dash proper (dash itself peaks at `540 u/s` but is i-frame-gated and cannot be steered or extended). | Prevents degenerate uncapped surf/kite loops; keeps `480` reachable only via skilled input. |
| G5 | **Bounded chaining.** Any impulse feeding another impulse decays geometrically (`0.6×` carry-over per chain hop). No infinite engines. | Pillar 2 "bounded by geometric decay, never infinite". |
| G6 | **No pay-to-move.** Every constant in this spec is in-match skill/economy, never shop/monetization. | DESIGN.md anti-P2W stance. |

---

## 1. The Unified Knockback & Momentum Law

### 1.1 Current (legacy) behavior — the bug we are designing *out*

Today `apply_knockback` (combat.rs) writes a single `Knockback { vx, vy }` overwriting any prior impulse, applied as a *fixed displacement share* over 6 ticks, and a new knockback **replaces** a dash in flight (and vice versa: `begin_dash` overwrites knockback). Knockback is displacement-driven, not velocity-driven; there is no friction, no addition, no surfing. This is the "organ with no circulatory system."

### 1.2 The Law

Replace the Sprout body's single `Option<Knockback>` with an additive momentum vector, updated once per tick in `step.rs` movement resolution:

```
Momentum state (per Sprout):
  vel: (f32, f32)        // additive momentum velocity, u/s
  impulse_events: u32    // count of distinct impulse grants within last 90 ticks (3 s) — Flow meter

Per tick (tick t, dt = 1/30):
  vel[t+1] = vel[t] * FRICTION^(1) + Σ impulses_granted_this_tick
  capped_speed = 480.0 u/s
  if |vel[t+1]| > capped_speed: vel[t+1] = normalize(vel[t+1]) * capped_speed
  displacement = input_motion + vel[t+1] * dt     // input and momentum are ADDITIVE and independent
```

**Constants (new, `crates/sim/src/config.rs`):**

| Constant | Value | Meaning |
|---|---|---|
| `MOMENTUM_FRICTION` | `0.78` per tick | Velocity retained each tick. Half-life ≈ 2.8 ticks (~93 ms); an impulse of `V` covers ≈ `V * dt / (1 - 0.78)` ≈ `4.5 * V / 30` u total. A `480 u/s` impulse travels ≈ `72 u` (1.1 tiles). |
| `MOMENTUM_SOFT_CAP` | `480.0` u/s | G4 cap on the additive channel (input sprint speed is *added on top* but input motion is separately capped at sprint `320`+bonuses ≤ `+50%`). |
| `MOMENTUM_INPUT_BRAKE` | `0.85` per tick while moving *against* momentum | Holding input opposite to `vel` bleeds momentum 2.3× faster than friction alone: skilled players can land precisely; panicked players slide. |
| `IMPULSE_CHAIN_DECAY` | `0.6` | G5: momentum granted *from a source the player's own momentum created* (e.g. wall-slam ricochet, Domino Timber push-back) is scaled by `0.6` per prior chain hop. |

**Impulse sources and magnitudes (u/s granted to the additive channel):**

| Source | Impulse | Direction | Ticks (tell) |
|---|---|---|---|
| Police laser / turret bullet hit | `330` | away from attacker | instant |
| Spike wall contact | `240` | away from wall normal | instant |
| Boss slam (Bulldozer Mech / Mega-Lumberjack) | `420` | radial from impact point | 6-tick windup (visible slam telegraph) |
| Melee hit (any faction) | `180` | away from attacker | instant |
| Razor Dash (`Space`) | `540` | input direction, 10 ticks, i-frames (unchanged) | n/a |
| Seed Mortar fire | `60` recoil | opposite of aim | instant |
| Seed Dart fire | `25` recoil | opposite of aim | instant |
| Wall-Slam ricochet (you slam into a wall) | `0.6 ×` incoming | reflected | instant |

**Key semantic change:** knockback and dash no longer *cancel* each other. Dash i-frames still negate incoming *damage* while dashing, but the impulse lands on the momentum channel the instant dash ends (if within its 6-tick grant window). This single change creates the entire Layer-3 tech tree.

### 1.3 Tech 1 — Knock-Surfing

**Definition:** Converting an incoming hostile impulse into personal burst speed by aligning your own input with it.

**Mechanics (exact):**
1. Hostile impulse lands (e.g. Police laser: `330 u/s` away from the shooter).
2. If the player's input direction is within **`±60°`** of the impulse direction **on the tick the impulse is granted** (`surf_window = 1 tick` = 33 ms), the impulse is a **Surf**: it is boosted to `1.25 × 330 = 412 u/s` and its friction decay is halved (effective `FRICTION 0.89`, ~9-tick / 300 ms tail).
3. Stacking Sprint (`320` input, additive) on top: total instantaneous speed = `320 + 412 = 732` → clamped by the G4 architecture: input motion and momentum are separate channels; momentum clamps at `480`; input contributes `320`. Effective display speed peaks at **`480` momentum + aligned `320` input = but momentum replaces input when exceeded** — final rule: **effective speed = max(|input_speed|, |vel|) + min(|input_speed|, |vel|) × 0.25**. With surfed `412`: `412 + 80 = 492` → **player-facing cap: `480 u/s`** (the 12 overshoot is clipped by `MOMENTUM_SOFT_CAP`). This is the advertised "burst above 320 up to 480".
4. Firing a Dash into the surf tail (Space during the 300 ms window) *replaces* `vel` with the dash's `540` (dash is its own state, i-frames intact) and **refunds 10 Energy** on perfect surf timing — the risk/reward for deliberately eating a laser.

**Surf-grant table:**

| Incoming impulse | Surf-boosted | With aligned sprint (peak, 1 tick) | Duration (0.89 decay) |
|---|---|---|---|
| Melee `180` | `225` | `~480` clipped | 9 ticks (300 ms) |
| Spike wall `240` | `300` | `480` clipped | 9 ticks |
| Police laser `330` | `412` | `480` clipped | 9 ticks |
| Boss slam `420` | `480` (cap) | `480` | 9 ticks |

**Tell (counter-readable):** Surfed players emit a green streak line along `vel`; the 1-tick window is exactly the laser's flight time minus lead — the shooter *sees* a stationary sprinter facing away and can bait a surf by faking the shot (release-aim telegraph: police laser has a 4-tick charge glow).

**Energy rules:** Surfing costs no Energy. It costs *positioning*: you must accept the enemy's chosen knock direction.

### 1.4 Tech 2 — Mortar Recoil-Gliding

**Definition:** Weapon recoil as a self-propulsion system; rocket-jumping for gardeners.

**Mechanics (exact):**
- Seed Mortar fire: `60 u/s` recoil opposite aim (one tick, standard friction — travels ≈ `9 u` alone, i.e. nothing).
- Seed Dart fire: `25 u/s` recoil.
- **Recoil-Glide rule:** recoil impulses *sum with* current momentum without clipping: while `|vel| ≥ 200 u/s`, each recoil impulse is doubled to `120 u/s` (mortar) / `50 u/s` (dart) and granted with `FRICTION 0.90` for that tick. This is G5-safe: it cannot *start* an engine from standstill (raw recoil at rest stays cosmetic), it can only *sustain* momentum created by dash/surf.
- **Rocket-Gap:** Firing the mortar *while airborne in a dash's impulse window* (the 10-tick dash grant) at a downward angle converts up to `0.35 × 540 = 189 u/s` of dash impulse into horizontal travel after the dash ends (dash state ends, momentum persists at `189 ×` friction tail ≈ 6-tick glide, ≈ `28 u` extra range). Combined with surf this crosses ~3.5 tiles of gap — enough to cross a Spike-wall choke but never a base wall line.
- Mortar recoil also interacts with terrain: recoil into a Vine/Spike wall self-stings (`20` thorn damage + `0.35` slow) — a real cost, not free mobility.
- **Cooldown interlock:** Mortar `RANGED_COOLDOWN = 0.4 s` (12 ticks) naturally rate-laps the glide: sustained recoil-glide tops out at `+120 u/s` per 12 ticks against `0.78` decay — steady-state extra speed ≈ `+95 u/s`, i.e. recoil-glide raises effective travel speed from `320` to ~`415`, always under the `480` cap, always audible (`mortar thump` + audible player-only wind-loop at `>380 u/s`).

**Counter-tell:** the mortar's 16-tile range and loud report make recoil-gliders trivially locatable; Cryo-Nets (§5) specifically tax sustained `>380 u/s` travel.

### 1.5 Tech 3 — Wall-Slam Crits

**Definition:** Turning enemy momentum into damage by placing them into geometry.

**Mechanics (exact):**
- When an entity's momentum channel carries it into a **Vine Wall, Spike Wall, or Mature/Ancient/Golden Tree** collision at **impact speed ≥ `240 u/s`** (post-friction, measured at the collision tick), a **Wall-Slam** triggers:
  - **Impact damage:** `(impact_speed / 480) × 55`, rounded — i.e. `28` at `240 u/s`, `55` at `480 u/s` (soft cap). Applied *in addition to* the wall's own contact effects (thorns/poison).
  - **Stun:** `0.5 s` = **15 ticks** (`stunned` status; blocks input motion, momentum decays with `FRICTION 0.5` during stun — the victim skids visibly).
  - **Slammer credit:** the last entity to apply a hostile impulse to the victim within the previous **30 ticks (1.0 s)** is credited the kill/damage and a bounty feed line ("`Oak slammed Leshy_04 into a Spike Wall — 41`").
- Walls take `25%` of impact damage back (structures degrade from being used as weapons — G3/G5).
- **Direction requirement:** the impact must be *within `90°` of the impulse direction* the slammer applied — i.e. the slammer genuinely aimed the victim; incidental wall bumps at < `240 u/s` do nothing.
- **GaiaTitan (knockback-immune) and dashing Sprouts** cannot be slammed (i-frames); Bulldozer Mechs are **slam-reflective**: slamming a Mech reverses `0.6 ×` impulse back onto the slammer (using a Mech as a wall is punished).

**Design intent:** This converts melee from an HP race into a positional game: Police turrets and Spike corridors become *slam arenas* their owners must think about, and every knockback source in the game becomes a weapon the *victim's enemies* can also use.

---

## 2. The 5-Layer Movement Stack ("Sprout Flow")

Layers are **skill gates**, not unlocks. Every layer uses only the §1 law.

### Layer 1 — Walk / Sprint (baseline)
- Walk `180 u/s`, Sprint `320 u/s`, `12 Energy/s` drain, `3 Energy/s` regen (current constants, unchanged). Sprint is input-only: momentum channel at zero. **Counter:** trivial — any slow.

### Layer 2 — Grove-Glide (plant-cancel momentum)
**Problem being fixed:** planting a Sapling (Slot 1, `2` wood) currently requires standing still-ish for a frame; masters should lay "tree highways" at full sprint.
- **Input buffer:** the plant action queues a **6-frame (200 ms) buffer**. If the player presses `1` while sprinting, the plant executes when legal (resource check, tile free) *without zeroing velocity* — planting applies **no momentum penalty** if the buffer resolves within the 6 frames.
- If planting resolves *outside* the buffer (player stops to plant), the legacy behavior applies: a `1`-tick `50%` input cut (subtle plant lag, felt as "heaviness").
- **Grove-Glide streak:** consecutive plants resolved from the buffer keep a hidden streak counter; at streak ≥ `3`, each buffered plant grants `+30 u/s` for 6 ticks (a faint speed ribbon from tree to tree) — enough that a master laying 6 trees in a lane travels at ~`350` effective rather than stutter-planting at `~250` average. **G5:** the `+30` impulse is a `0.6`-class (chain-decayed) impulse: it never stacks with itself, and it is consumed (zeroed) by any knockback received.
- **Counter-tell & tax:** buffered plants still cost `2` wood each and emit the plant sound; a sprint-planter is audible and visible (dirt-kick particles) and their highway is flammable/climate-coupled (Loop 2 thermostat spec). Enemy Cryo-Net (§5) on the lane converts the highway into a slow corridor.

### Layer 3 — Knock-Surf & Recoil-Glide
Fully specified in §1.3–§1.4. Layer-3 proficiency = *external* momentum (enemy impulses, own recoil). **Counters:** §5 (Vine Snares, Cryo-Nets, bait-shots, slam-reflective Mechs).

### Layer 4 — Thorn-Skip / Dash-Break (slow conversion)
**Definition:** Dashing *out of* a Cryo/Thorn slow converts the slow's remaining duration into a burst.
- When a dash (`Space`) begins while `statuses.slowed > 0`, the slow is **cleared** and converted: `vel += 25% × SPRINT_SPEED × (remaining_slow / max_slow)` — on a fresh full slow (Cryo `1.5 s`, `0.40`) that's `0.25 × 320 × 1.0 = 80 u/s` — plus the dash's own `540` grant, i.e. **the advertised `+25%` burst**, held as a **`0.6 s` (18-tick) momentum tail** with `FRICTION 0.90` after the dash's i-frames end.
- The conversion **consumes** the slow (it cannot be re-broken); dash costs `25` Energy as usual. So Thorn-Skip is strictly an *answer*, not a generator: you cannot slow yourself to go faster (self-slow sources — recoil into own vine — grant only `0.5 ×` conversion).
- **Counter-tell:** the dash-break emits a white-blue "shatter-streak" — the Cryo shooter instantly knows the target is slow-immune for the next `1.5 s` and should switch targets or drop a Snare (Layer-4 cannot break *roots*; snares are not slows).

### Layer 5 — Flow State
- **Trigger:** chaining **3+ distinct momentum techs** (any of: surf, recoil-glide tick streak ≥ 3, dash-break, wall-slam ricochet, grove-glide streak ≥ 3) within a rolling **90-tick (3.0 s)** window **while never letting effective speed drop below `260 u/s`** at any sampled tick.
- **Reward:** `15`-tick (0.5 s) grace on entry, then Flow persists while conditions hold:
  - `+15%` melee/chop speed: melee cooldown `0.5 s → 0.425 s` (13 ticks instead of 15), chop tick progress ×1.15.
  - Visual: faint emerald wind trail (client particle layer, `< 30` particles budget); audible soft chime layered under footsteps.
  - Flow **does not** grant movement speed itself (it only *rewards* Layer 1–4 play — keeping the cap honest).
- **Exit:** speed dips below `260`, stunned/rooted/snared, or 90-tick window expires without a new tech. Exit is silent except the trail fading.
- **Flow meter UI:** a thin emerald ring around the XP bar fills per tech; the *conditions* are visible, the *timing* is the skill.
- **Why it's counterable (G3):** Flow requires sustained ≥ `260 u/s` — exactly the profile Vine Snares and Cryo-Nets are tuned to catch (§5). A Flow player is a fast, predictable, loud target; forcing them to dodge a Snare usually breaks the `260` floor. Flow also paints them on the enemy minimap trail (visible for 2 s after Flow ends) — loud power, self-endangering.

---

## 3. Skill-Expressive Combat Upgrades

### 3.1 Perfect Bloom Window
- **Window:** `0.20 s` = **6 ticks**. Applies to `Space` class abilities (Razor Dash, Seed Burst, Titan Stomp, Warden Overgrowth, Solar Flare) at *release* (press-and-hold up to `0.8 s`, then release) and to `E` chop *swing release* (hold `E` up to `0.5 s` charge, release to swing).
- **Perfect release** (within 6 ticks of full-charge): effect × `1.5` (damage, heal, dash distance, sapling count) + crisp chime + one-petal flash. **Early/late release:** base effect. This converts the currently-mashable `E`/`Space` into a rhythm input with a readable charge arc (client draws a 6-tick "bloom arc" only after 10 uses — teaching then hiding).
- **Energy:** charge holds Energy at cost but refunds **50%** on Perfect — a per-swing economy for rhythmic players.
- **Counter-tell:** charging players glow faintly (visible charge, 0.5 s); the chime is global-audible within 8 tiles.

### 3.2 Axe-Parry / Deflect
- **Window:** `0.15 s` = **5 ticks** (including the swing's 2 active ticks + 3 pre-ticks). Activated by pressing `E` (a *tap*, not a charge — tap-vs-hold disambiguates Parry from Bloom charge; tap threshold `< 6 ticks`).
- **Effect:** an incoming projectile (Seed Dart `900 u/s`, Police Bullet `1000 u/s`, turret `1100 u/s`) within `MELEE_REACH × 1.25` (~1.6 tiles) and within a **±45° frontal arc** is **deflected**: ownership flips to the parrying player, velocity becomes `1.25 ×` original speed, direction = reflect-about-swing-arc-normal, aimed at the nearest enemy-faction entity within 12 tiles (auto-aim assist; manual aim if the player holds a direction key at parry tick).
- Parry does **not** refund melee cooldown: a successful parry *sets* `melee_cooldown = 0.5 s` (you traded your swing for the deflect).
- **Cooldown:** parry success grants `8`-tick (`0.27 s`) parry lockout; failure (whiff) is just the normal melee swing + its cooldown — parry is zero-risk-cost only in the Energy sense; timing risk is real.
- **Determinism note:** projectile deflection must flip `Projectile::owner` and preserve the deterministic tick order — resolved at the *projectile's collision tick*, before damage, so replays are stable.
- **Counter:** Bullets fired from within 3 tiles give a sub-9-tick flight time — inside human parry reaction (~10–12 ticks) — so point-blank shooters beat parries; parry is a mid-range dueling tool. Chainsaw Brutes' melee cannot be parried (only projectiles).

### 3.3 Domino Timber
- **Trigger:** felling (final chop) a **Mature, Ancient, or Golden** tree while the chopper's facing/swing direction is within **±30°** of the tree→chopper vector's opposite (i.e. you chop "into" the fall line).
- **Effect:** the trunk falls as a **3-tile directional crush zone** in the swing direction, resolving over **9 ticks (0.3 s)** — 3 sub-steps of 1 tile each (deterministic order: tile-by-tile at ticks +3, +6, +9):
  - **Damage:** `60` base (Mature) / `90` (Ancient) / `120` (Golden) AoE per entity/structure in each crushed tile (applied once per entity, not per sub-step).
  - **Knockback:** `300 u/s` impulse perpendicular-ish (away from trunk axis) — feeding Wall-Slam combos (§1.5): the true mastercombo is *Domino → knock enemy into their own Spike wall*.
  - **Structures:** enemy structures in the path take the same damage; **own** structures take `25%` (friendly fire exists but is forgiving).
  - **Chain:** a falling trunk hitting another Mature+ tree fells it in the *same* direction — a full grove domino line, each hop dealing `×0.85` damage (G5 geometric bound: max realistic chain ~6 trees before damage decays below chop value).
- **Cost & counter-tell:** the fall line telegraphs for 3 ticks before crush begins (trunk creak + tilt sprite); a 0.3 s crush is dodgeable by Layer 1–3 movement. Domino-ing a tree costs the *harvest*: a dominoed trunk drops only `50%` wood (you traded resources for area damage) — anti-farming-balance.
- **Bosses:** Bulldozer Mechs and Mega-Lumberjacks take only `25%` of Domino damage (they are the ones who normally do the crushing), but a Domino that hits a **CEO Polluter** applies the full impulse + a 6-tick stagger — the intended PvE set-piece.

---

## 4. Layer/Tech/Counter Matrix (the whole spec on one page)

| Tech | Input | Skill window | Peak speed | Punishes | Hard counter |
|---|---|---|---|---|---|
| L1 Walk/Sprint | WASD+Shift | — | `320` | — | any slow |
| L2 Grove-Glide | `1` mid-sprint | 6-tick buffer | `~350` | nobody (economy) | Cryo-Net on lane |
| L3 Knock-Surf | face impulse + sprint | **1 tick (33 ms)** | `480` (clipped) | the attacker | bait-shot; slam-reflective Mech |
| L3 Recoil-Glide | mortar fire in motion | sustain (12-tick rhythm) | `~415` | noise discipline | Cryo-Net, Vine Snare |
| L3 Rocket-Gap | mortar during dash | dash's 10 ticks | dash `540`→glide | gap geometry | wall lines, Mechs |
| L4 Thorn-Skip | `Space` while slowed | slow duration | `+80` burst, 18-tick tail | slow-spammers | roots/snares (unbreakable) |
| L5 Flow State | 3+ techs, ≥`260 u/s` | 90-tick chain | — (`+15%` chop) | — | Vine Snare + Cryo-Net pairing |
| Wall-Slam (combat) | aim knock into wall | impulse aim | — | melee HP-racers | don't stand near walls; GaiaTitan |
| Perfect Bloom | release timing | 6 ticks | — | mashers | pressure (interrupts charge) |
| Axe-Parry | `E` tap timing | 5 ticks | — | mid-range shooters | point-blank fire; Brutes |
| Domino Timber | chop direction | ±30° fall line | — | structure clusters | 0.3 s dodge; don't line your groves |

---

## 5. Hard Counters: Punishing Reckless Flow

The Flow-State speed demon is the strongest feel in the game; it must also be the most *trappable* profile. Both counters below are **invisible to the victim until armed/triggered** but **visible to their own team** and purchasable/inspectable — counter-knowledge, not counter-luck.

### 5.1 Vine Snares (invisible to enemies)
- **Placement:** LAW pips 2 ability / police-drone deployable: a ground snare on an **empty tile**, arming after **12 ticks (0.4 s)**, lifetime `45 s`, **invisible** to enemy players (friendly: faint dark-green leaf glint). Max **2 live snares per player**. Cost: `40` credits + `5` biomass.
- **Trigger:** any enemy entity crossing the tile with **effective speed ≥ `260 u/s`** (Flow floor) — snare tuning deliberately matches the Flow threshold. Slower entities *do not* trigger it (walkers pass safely over — snares punish *speed*, not presence).
- **Effect:** `statuses.rooted = 1.5 s` (**45 ticks**, not a slow — Layer 4 **cannot** dash-break a root; dash is disabled while rooted) + `25` vine damage + full **momentum channel zeroing** (Flow instantly broken — speed floor violated, tech window expires).
- **Counterplay to the counter:** snares are destroyed by AoE damage (mortar, Domino trunk, Gaia bloom growth) and are **revealed for 2 s** by the TECH-1 " ley-line ping" (solar aura pulse) within 6 tiles — so a suspicious Flow player can pre-clear a corridor at the cost of tempo (standing still to ping breaks their own Flow). A snared victim's teammates see the trigger glint and can counter-bait.
- **Why it's fair (G3):** the snare owner had to predict a *lane*, spend credits, and forgo the slot; the Flow player's trail (visible 2 s after Flow) is exactly the intel a sniper-trapper needs.

### 5.2 Cryo-Nets (SWAT tier 3 / Eco-Ranger tech)
- **Fired** as a projectile (`700 u/s`, 8-tile range, 0.5 s flight — readable), **AoE 1.5-tile radius** on landing, from the LAW-side of the house: Police Station tier 3 grants it to its owner's *allies* (the game's answer to its own SWAT Cryo bullets).
- **Effect on caught Sprouts:** `0.40` slow for `2.5 s` (**75 ticks** — long enough to outlast a Thorn-Skip conversion, since conversion consumed the *first* slow; a *second* net applied during the burst window re-slows at `0.4` because the skip lockout (8 ticks) plus consumed-slow rule means one net is skippable, **two overlapping nets are not** — the deliberate counter rhythm for net-carriers) + `15` chill damage + **momentum friction doubled** (`0.78 → 0.61`) for the slow's duration — surf tails die in ~2 ticks, recoil-glide stalls, and the ≥`260 u/s` Flow floor becomes unreachable for its whole duration.
- **Cost/rhythm:** net cooldown `6 s` (180 ticks), max 2 carriers per team-side structure; visible blue-white lattice in flight (parryable by Axe-Parry at the cost of the parry cooldown — a beautiful rock-paper-scissors: net → parry → point-blank laser → surf).
- **PvE use:** Cryo-Nets also root Bulldozer Mechs for `1.0 s` — making the SWAT side of the tech tree the anti-Mech answer, tying kinetic law into the boss loop.

### 5.3 The trapper's full answer to a 480 u/s Flow demon
1. Read the trail (visible 2 s post-Flow) → predict lane.
2. Pre-arm a Vine Snare mid-lane, hidden by a Spike wall's shadow.
3. Hold the Cryo-Net; fire *after* they dash (Layer-4 skip bait exhausted).
4. If they survive via parry, the point-blank laser still lands — and a *baited* laser is exactly what a great surfer eats. The loop closes: mastery vs mastery, all inside one deterministic tick budget.

---

## 6. Simulation, Netcode & Determinism Notes

- All windows are **tick-counted integers**; client renders at 60 FPS from snapshots and *predicts* only Layer-1 input motion (existing interpolation contract). Momentum channel is server-authoritative — client shows streaks/trails from snapshot velocity deltas, never simulating them.
- `MOMENTUM_SOFT_CAP`, friction, and all §1 tables live in `config.rs` as `pub const` (single source of truth for client HUD scaling and the playtest-gate speed-drift check — `WALK/SPRINT` remain `180/320` untouched, preserving the `[NETCODE_BUG]` gate).
- Parry/deflect and Wall-Slam credit resolution occur at fixed tick boundaries in `step.rs` ordering: (1) impulse grants, (2) momentum decay, (3) movement + collision (slam detection), (4) projectile flight + parry check, (5) ability/melee resolution. Documented here so the golden determinism test stays green.
- Proposed determinism tests (to add in `crates/sim/src/tests.rs` when implemented): `surf_cap_480`, `recoil_glide_cannot_bootstrap` (recoil alone from rest never exceeds `120 u/s`), `thorn_skip_consumes_slow`, `flow_breaks_on_root`, `domino_chain_decays_085`, `snare_requires_260` (walker at `180` does not trigger), `parry_flips_owner_deterministically`.

---

## 7. Tuning Ledger (all numbers in one table, for the balance critic)

| Value | Set here | Rationale |
|---|---|---|
| Friction | `0.78/tick` | 93 ms half-life: recoverable but visible slide |
| Momentum cap | `480 u/s` | 1.5× sprint; reachable only via Layer 3 |
| Surf window | 1 tick (33 ms) | hard-execution ceiling, humanly learnable |
| Surf boost | `×1.25`, friction `0.89`, 9-tick tail | ≈300 ms of 400+ speed |
| Mortar recoil | `60` (→`120` sustained) | sub-threshold alone; sustains engines |
| Rocket-Gap carry | `0.35 ×` dash impulse | ~3.5-tile gap max |
| Wall-Slam threshold | `240 u/s` impact | below accidental bumps, above aimed slams |
| Slam damage/stun | `≤55` / 15 ticks | never exceeds melee+wall thorn sum |
| Grove-Glide buffer | 6 ticks (200 ms) | matches input-buffer genre standard |
| Grove streak bonus | `+30 u/s`, 6 ticks, chain-class | small, decaying, consumes on knock |
| Thorn-Skip | `+25% × sprint`, 18-tick tail | one answer per slow, 8-tick lockout |
| Flow threshold | 3 techs / 90 ticks, floor `260 u/s` | 3 s chain, generous but fragile |
| Flow reward | `+15%` chop (cd `0.5→0.425 s`) | speed-agnostic reward |
| Perfect Bloom | 6-tick window, `×1.5`, 50% Energy refund | rhythm, not stat |
| Parry | 5-tick window, `±45°`, `×1.25` speed | dueling tool, beaten point-blank |
| Domino | 3 tiles / 9 ticks, `60/90/120`, `×0.85` chain | set-piece, 50% wood cost |
| Snare | invisible, `≥260 u/s` trigger, 45-tick root | Flow floor mirror |
| Cryo-Net | `0.40` slow 75 ticks, friction `0.61` | outlasts one skip; needs 2 to lock |

---

## 8. Open Questions for Loop 3/5 (flagged, not decided here)

1. Client particle budget for Flow trails & surf streaks (Loop 4/5 juice spec — proposed `< 30` particles/player, pooled).
2. Whether Flow State's emerald trail appears on the **shared minimap** (proposed: yes, 2 s tail) — PvP intel vs. privacy of mastery; escalate to balance critic in Loop 5.
3. Bot AI adoption: which layers Farmer/Raider/Eco-Guardian bots should visibly *use* (proposed: Raider uses Layer 2–3 at reduced skill so the tech is *teachable by watching*).
