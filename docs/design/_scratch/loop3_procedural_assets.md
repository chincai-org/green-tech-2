# Loop 3 — Procedural Asset Specification (Canvas 2D / SVG / WebAudio)

**Zero-dependency, zero-download asset spec for `03-COLLECTIBLES-AND-ASSETS.md`.**
Every visual is Canvas 2D path drawing or inline SVG; every sound is `AudioContext` synthesis. No PNG/MP3 additions — the only existing assets (`client/assets/img/*.png`, `assets/audio/footstep.mp3`) remain untouched.

**Scope of this document:** exact, implementation-ready parameters (hex palettes, stroke widths, composite modes, geometry, oscillator recipes) so that `client/js/renderer.js`, `client/js/particles.js`, `client/js/hud.js`, and `client/js/audio.js` can draw/synthesize every Loop 3 collectible, chain, and cryptid at 60 FPS.

**Related docs:** `LORE.md` (palette canon §4), `_scratch/loop2_kinetic_combat.md` (Perfect Bloom §3.1, Axe-Parry §3.2, Domino §3.3, Flow-State Layer 4), `_scratch/loop2_chain_engines.md` (Ley-Line Chain 1, Bramble Chain 3), `_scratch/loop2_competitive_mastery.md` (SSS "Leshy's Avatar" §1.5).

---

## 0. Global Conventions (read first)

### 0.1 Rendering model & coordinate space
- All coordinates are **CSS pixels in world space** (1 tile = `64.0` units), matching `Renderer.worldToScreen()`. Entity draw sizes follow existing `TREE_SZ` scaling (Sapling 24 → Ancient 76).
- DPR: `renderer.js` already scales the backing store (`dpr` clamped 1..=2). All specs below are in CSS px; no extra scaling required.
- **`TICK` = 33.33 ms** (30 TPS). All animation phases are expressed in seconds, driven by `performance.now()` (already the pattern in `renderer.js` `draw()` loop).

### 0.2 Shared core palette (extends `LORE.md` §4 — do not re-define per asset)
| Token | Hex | Use |
| :--- | :--- | :--- |
| `FOREST` | `#1c6340` | ground base (unchanged) |
| `GOLD` | `#ffd700` | luck, relics, SSS, Firebird feather |
| `EMBER` | `#ff7b25` | Firebird accent, fever, cursed glow |
| `IRON` | `#808080` | Guild metal |
| `RUST` | `#6e3b1f` | cursed relics, Guild rust |
| `MOSS` | `#4a7c2f` | Leshy green, mutated-foliage base |
| `WHITE_FLASH` | `#ffffff` | parry frame, bloom petal, surge flash |

### 0.3 Composite-mode rules (perf + look)
- `ctx.globalCompositeOperation = "lighter"` **only** inside small local save/restore blocks, and only for: relic ground auras, bioluminescent dots, ember ribbons, ley arcs, parry flash, SSS aura, shockwave rings. **Never** for full-screen fills (would break the dark-forest readability).
- Glow recipe (no `shadowBlur` — it is a 60 FPS killer): draw the shape **3×** at `globalAlpha` 1.0 / 0.45 / 0.18 with stroke widths `w`, `w×2.4`, `w×5` in `lighter` mode. This is the "poor-man's bloom" used throughout; every spec below that says `glow(w)` means exactly this.
- **Cache static art.** All 16 relic badges, 10 strain mini-canopies, and 12 cryptid body stamps are drawn **once** to offscreen canvases (`document.createElement("canvas")`, 2× size for crispness, `drawImage` scaled down) in a lazy `Atlas` map (`renderer.js` private `_relicAtlas` etc.). Live per-frame code only draws the cached stamp + animated overlays. This is the same pattern as the existing PNG cache but fully procedural.

### 0.4 Particle budget (extends `particles.js` pool, POOL_SIZE 512)
New `PARTICLE_STYLES` entries (gravity in px/s², life in s):
```js
relicGlint: { color: "#ffd700", gravity: 40,  life: 0.8, size: 2,   flicker: true },
emberRibbon:{ color: "#ff7b25", gravity: -25, life: 0.6, size: 3,   flicker: true },
spore:      { color: "#40e0d0", gravity: -35, life: 2.2, size: 2.5, flicker: true },
windRibbon: { color: "#2ecc71", gravity: 0,   life: 0.5, size: 3,   streak: true },
barkShard:  { color: "#4a3728", gravity: 420, life: 0.9, size: 4 },
paleBirch:  { color: "#e8f0e6", gravity: 300, life: 1.0, size: 3 },
crackle:    { color: "#fff7ae", gravity: 0,   life: 0.15, size: 2,  streak: true },
feather:    { color: "#ffd700", gravity: 25,  life: 2.4, size: 5,   flicker: true },
```
Flow-State ribbon hard cap: **< 30 live particles** (loop2_kinetic Layer 4 mandate).

### 0.5 SVG usage rule
Inline SVG is used **only** where DOM/CSS already exists: HUD badge slots (side-box tooltips, Almanac modal entries, kill-feed icons). Use one `<svg viewBox="0 0 24 24">` per badge with the path data given per asset below (same geometry as the Canvas version — one source of truth, drawn twice). In-world rendering is **always Canvas**.

---

## 1. Procedural Canvas 2D & SVG Art Specs

### 1.0 Relic ground-drop state (shared by all 16)
A dropped relic renders as: cached 24×24 badge stamp + pulsing aura + idle bob.

- **Aura:** radius `r(t) = 26 + 4·sin(2π·t/1.2)` px. `lighter` mode, `fillStyle` radial gradient centered on badge: color stops `0: rgba(accent,0.55)`, `0.6: rgba(accent,0.18)`, `1: rgba(accent,0.0)`. Cursed relics (`RUST` accents) additionally emit 1 `smoke`-style particle per 0.5 s (visible heat tell, Pillar 5).
- **Bob:** badge stamp translateY `3·sin(2π·t/1.6)` px.
- **Glint:** every 2.0 s a 4-point spark star (see §1.5.4) at a random badge corner, `accent` color.
- **Ownership ring:** the 1-slot holder shows a 3 px `accent` ring arc (240°) around their feet, rotating at 1 rev / 4 s — the "hot-potato" tell for bounty hunters.
- Cursed relics: aura hue oscillates `accent → RUST` (lerp over 3 s, loop) — the cursed bargain is visible at a glance.

### 1.1 The 16 Relics — "Leshy's Curiosities" (24×24 badge specs)

Coordinate system: `0..24` x/y, badge sits on a **shared badge plate** drawn first for all: rounded-rect `x=1,y=1,w=22,h=22,r=5`, fill `rgba(20,32,24,0.85)`, stroke `accent 1.5 px`. The 24×24 silhouette below draws *on* the plate. All strokes `2 px` unless noted. `cx=12, cy=12` center.

| # | Relic | Accent hex | Silhouette (draw instructions) | Rule-bend tag (tooltip) |
| :-- | :-- | :-- | :-- | :-- |
| 1 | **Firebird Feather** | `#ff7b25` | Quill: line `(12,21)→(12,8)` stroke `#8a5a2b` 2.5px. Plume: quadratic curves from `(12,8)` bulging left/right to tip `(12,3)`: `moveTo(12,8) quadraticCurveTo(7,6,12,3) quadraticCurveTo(17,6,12,8)` fill `EMBER`. Inner glow line `(12,18)→(12,6)` stroke `GOLD` 1px, `lighter`. | `E` chop applies Firebird Frenzy chance ×2 |
| 2 | **Koschei's Needle** (cursed) | `#6e3b1f` | Needle: line `(12,20)→(12,4)` stroke `#c0c0c0` 1.5px; eye ellipse at `(12,19)` rx2 ry3 stroke only. Egg outline behind: ellipse `cx12 cy12 rx8 ry10` stroke `RUST` 1.5px, no fill (needle-in-egg). Drip: 1 `smoke` particle every 0.5 s. | +35% chop damage; holder takes +heat/s |
| 3 | **Golden Egg** | `#ffd700` | Egg: `ellipse(12,13,6,8)` fill `GOLD`, stroke `#b8860b` 1.5px. Highlight arc: `arc(10,10,4, π, 1.5π)` stroke `#fff8c9` 1.5px `lighter`. | +40% Golden Acorn (credit) gain |
| 4 | **Alatyr Stone** | `#40e0d0` | Rounded stone: `roundRect(6,8,12,9,3)` fill `#2c5a55`, stroke `#40e0d0` 1.5px. Runic glow: 3 short lines `(9,12)→(11,10)`, `(11,14)→(13,12)`, `(14,11)→(15,13)` stroke `#7fffd4` 1px `lighter`. | Ley-line hop 3 decay δ 0.6→0.75 |
| 5 | **Fern Flower** | `#ff69b4` | Stem `(12,21)→(12,12)` stroke `MOSS` 2px. Flower: 5 petals, for `i=0..4`: ellipse at angle `i·72°`, center `(12,9)`, `rx2.5 ry4` rotated to point outward, fill `#ff69b4`. Center dot `arc(12,9,1.5)` fill `GOLD`. | Invisible while standing still > 2 s (camouflage) |
| 6 | **Living Water Vial** | `#00ced1` | Vial: `roundRect(9,7,6,12,2)` fill `rgba(0,206,209,0.25)`, stroke `#9ad1d4` 1.5px. Water: fill `roundRect(10,12,4,6,1)` `#00ced1`. Cork `rect(10,4,4,3)` fill `#8a5a2b`. Bubble: 1 `spore` particle / 3 s. | Heals 8 HP per tree you plant |
| 7 | **Dead Water Vial** (cursed) | `#4b0082` | Same geometry as #6 but water fill `#4b0082`, vial stroke `RUST`, bubble = `smoke` particle. Vial tilt: rotate stamp `−8°` (it never sits straight). | +50% parry window (5→7.5 ticks); Energy regen −25% |
| 8 | **Rusalka's Silver Comb** | `#c0c0c0` | Comb: back `roundRect(5,8,14,4,2)` fill `#c0c0c0`; 6 teeth lines `x=7..17 step 2`, from `y=12` to `y=19`, stroke `#e8e8e8` 1.5px. Water drop: `arc(9,6,1.5)` fill `#7fd4d9`. | Wet status self-applied on demand (chain-bait) |
| 9 | **Baba Yaga's Iron Tooth** (cursed) | `#6e3b1f` | Molar silhouette: crown `roundRect(6,10,12,6,2)` fill `IRON`, two roots: lines `(9,16)→(9,21)`, `(15,16)→(15,21)` stroke `IRON` 3px; inner crack line `(12,10)→(12,15)` stroke `RUST` 1.5px. | Knockback you deal +30%; you receive +15% |
| 10 | **Vasilisa's Doll** | `#ffb7c5` | Body: `roundRect(8,12,8,8,2)` fill `#d4a373`; head `arc(12,9,3.5)` fill `#ffd9b3`; scarf triangle `moveTo(8,7) lineTo(16,7) lineTo(12,12)` fill `EMBER`. Tiny broom line `(17,16)→(21,20)` stroke `#8a5a2b` 1.5px. | Death-drop penalty 40%→25% wood |
| 11 | **Grey Wolf Fang** | `#e8e8e8` | Fang: `moveTo(8,6) quadraticCurveTo(12,4,16,6) quadraticCurveTo(14,14,12,20) quadraticCurveTo(10,14,8,6)` fill `#f5f5f0`, stroke `#b8b8b0` 1px. Gum line arc `(12,6,4, π, 2π)` stroke `#a0522d` 1.5px. | Sprint speed +12% (under the +50% cap) |
| 12 | **Zmey Scale** | `#7cfc00` | Scale: `arc(12,12,6, 0, π)` fill `#2e5b1f`; scalloped edge: 3 arcs `arc(9,12,2)`, `arc(12,12,2)`, `arc(15,12,2)` stroke `#7cfc00` 1px on the flat edge. Ridge line `(12,6)→(12,12)` stroke `#a8ff7a` 1px `lighter`. | Melee applies 1 poison stack on hit |
| 13 | **Domovoi Ember** | `#ff4500` | Ember blob: `arc(12,13,5)` fill `#ff4500` `lighter`; inner white-hot core `arc(12,13,2)` fill `#ffe4b3` `lighter`; hearth-stone arc under: `arc(12,20,4, π, 2π)` stroke `IRON` 1.5px. Flicker: alpha `0.8+0.2·sin(2π·t/0.3)`. | Passive +2 Energy/s while inside own base radius |
| 14 | **Sivka-Burka Bridle** | `#daa520` | Strap: `arc(12,10,6, 0.2π, 1.8π)` stroke `#daa520` 2.5px; buckle square `rect(10,8,4,4)` stroke `GOLD` 1.5px; rein: quadratic `(12,4) → (18,8) → (21,12)` stroke `#8a5a2b` 1.5px. | Dash cooldown −20% |
| 15 | **Reed Pipe** | `#9acd32` | Pipe: `roundRect(7,13,12,4,2)` fill `#9acd32` stroke `#6b8e23` 1px; 3 finger-holes `arc(10,15,1)`, `arc(13,15,1)`, `arc(16,15,1)` fill `#2e4a1a`; mouthpiece cut `rect(19,12,3,2)` fill `#6b8e23`. Note glyph: floating `♪` text 8px `MOSS` (Almanac/SVG only). | Noise aggro pings −50% radius |
| 16 | **Amber Bead** | `#ffbf00` | Circle `arc(12,12,7)` fill `rgba(255,191,0,0.45)` stroke `#b8860b` 2px; trapped pre-historic sprout: tiny 2px leaf `ellipse(12,12,2.5,4)` fill `#4a7c2f` `lighter`; light streak line `(8,9)→(14,15)` stroke `#fff2b3` 1px `lighter`. | Buff durations on you +25% |

**SVG variant (Almanac modal + side-box tooltip, all 16):** same geometry, wrapped as:
```html
<svg viewBox="0 0 24 24" width="24" height="24"><path d="…" fill="ACCENT" stroke="#0000"/></svg>
```
Path data is generated once per relic by a `relicSvgPaths` table in `hud.js` (hand-written `d` strings matching the Canvas silhouette above; stroke-only elements become `fill:none; stroke:…`). Killed-holder feed icons reuse the same `<svg>` node cloned.

**Perf:** 16 cached stamps (24×24 @2× = 48×48 px each ≈ 3 KB GPU). Aura = 1 radial gradient per visible drop; gradients are created per-frame only for drops in viewport (typically 0–3).

---

### 1.2 The 10 Mutated Tree Strains

Rendering slot: the existing tree draw path in `renderer.js` (`TREE_SZ` sizes) gains a `strain` field on the tree entity (protocol bitfield, Loop 3 server work). Strain = cached **canopy overlay stamp** + **bark replacement** + **per-frame FX**. Base trunk geometry stays the legacy `tree.png`/procedural trunk; strains overlay.

Trunk draw base (shared, when strain replaces the PNG): `fillRect` rounded trunk `roundRect(-4·s, -8·s, 8·s, 16·s, 2)` bark color, where `s = TREE_SZ[stage]/56`.

| # | Strain | Bark hex | Canopy hex | Canopy shape spec | Signature FX |
| :-- | :-- | :-- | :-- | :-- | :-- |
| 1 | **Bramble** (loop2 Chain 3) | `#2a0a3a` | `#4a148c` | Spiky star: 8-point star polygon `r_outer = 0.55·sz`, `r_inner = 0.28·sz`, rotated 22.5°; fill `#4a148c`, stroke `#7b2fbf` 1.5px. Thorns: 6 outward triangles on the star's outer vertices, 4px, fill `#1a0526`. | Rooted victims show 3 vine curves gripping feet (quadratic arcs, `#4a148c` 2px). Mutation crack-hiss = audio §2. |
| 2 | **Blessed Golden** (LORE §3.4) | `#b8860b` | `#ffd700` | Standard canopy circle (legacy shape) but fill `GOLD` at `alpha 0.9`, `lighter` glow(w=3). `✨` glyph above while Sapling. | 2 `relicGlint` particles / s; yield ring on harvest. |
| 3 | **Rusalka's Weeper** | `#3a5f4a` | `#7fd4d9` | **Weeping canopy:** ellipse `rx 0.5·sz, ry 0.3·sz` at top; 7 weeping curves from ellipse bottom edge `x = -0.35..0.35·sz`, each `quadraticCurveTo(x+0.08·sz, 0.35·sz, x+0.02·sz·sway, 0.7·sz)` where `sway = sin(2π·t/3 + i)` — the whole tree sways like hair underwater. Stroke `#7fd4d9` 2px, no fill (hair strands). | Drops 1 `paleBirch`… no — 1 water `spore` particle / 2 s; **wet zone ring** `arc r=64` stroke `rgba(0,206,209,0.25)` 1px. |
| 4 | **Ironbark** | `#5a6a7a` | `#3a5f4a` | Standard canopy, but bark: **metallic highlights** — 3 vertical strokes on the trunk `(-2·s,-6·s)→(-2·s,4·s)` etc., stroke `#b8c4d0` 1.5px at `lighter`, offset per stroke `x=-2s,0,+2s`, each with 1px `#e8f0ff` core line. Canopy gets iron rib: `arc` cap over canopy top stroke `#b8c4d0` 2px. | Chop spark: `crackle` particles instead of `wood` (metallic ring audio variant). |
| 5 | **Glowcap Sporeling** | `#2e5b1f` | `#1e7a4a` | Canopy: 3 overlapping circles (r `0.3·sz`) at 120° spacing; fill `#1e7a4a`. **Bioluminescent spore dots:** 12 dots at fixed golden-angle positions `θ_i = i·137.5°`, radius `0.35·sz`, each `arc(r=2)` fill `#40e0d0` `lighter`, alpha `0.5+0.5·sin(2π·t/2+i)` (phase-staggered twinkle). | Emits 1 `spore` particle / 1.5 s (rises). Night-tinted events make dots the dominant read (Tesla-grove feel, loop2 Chain 1 tell). |
| 6 | **Cinderbark** | `#1a1a1a` | `#3a2a1a` | Canopy: jagged 6-point star (like Bramble but sagging: outer vertices droop `+4px` y). Fill `#3a2a1a`. **Ember cracks:** 3 lightning-shaped strokes on trunk: `moveTo(0,-4s) lineTo(2s,-2s) lineTo(-1s,0) lineTo(1s,2s)`, stroke `EMBER` 1.5px `lighter`, alpha flicker `0.6+0.4·sin(2π·t/0.25)`. | 1 `emberRibbon` particle / 2 s; burns 2× faster (dry tinder, loop2 counterplay ①). |
| 7 | **Frost Birch** | `#e8f0e6` | `#a8d8ea` | Canopy: standard ellipse but **canopy stroke `#e8f0e6` 2px, fill `rgba(168,216,234,0.55)`** (translucent ice). Trunk bark `#e8f0e6` with dark eye-mark scars: 2 short `#3a3a3a` 1px dashes. | Chill dust: 1 `paleBirch` particle / 3 s; chills enemies in 1 tile (Cryo tech tie-in). |
| 8 | **Zmey-Tongue** | `#5a2a0a` | `#a02020` | Canopy: 3 **forked** tongue shapes (like a snake tongue rotated to 3 directions, 120° apart): each = two quadratic curves from canopy center out to `0.5·sz`, tips 6px apart, fill `#a02020` stroke `#ff4040` 1px. | Hiss cloud: canopy alpha breathes `0.85+0.15·sin(2π·t/2.5)`. Poison contact (Zmey Scale synergy). |
| 9 | **Crystal Sap** | `#8a5a2b` | `#ffbf00` | Canopy: hexagon `r = 0.45·sz`, fill `rgba(255,191,0,0.35)`, stroke `GOLD` 1.5px. Facet lines: 3 chords across hexagon, stroke `rgba(255,229,84,0.6)` 1px. Light refracts: 1 rotating gleam line through center, `rotate(t·0.8 rad/s)`, stroke `#fff2b3` 1px `lighter`. | Harvests drop Amber Bead shard particles (`relicGlint`). |
| 10 | **Smokebriar** | `#3a3a3a` | `#555555` | Canopy: standard shape, fill `#555555`, **smog shading**: 3 horizontal `rgba(85,85,85,0.4)` bands across canopy, each 3px, offset y = `-0.1·sz, 0, +0.1·sz`. Soot drips: 2 short `#1a1a1a` 2px strokes from canopy bottom. | Emits 1 `smoke` particle / 2 s; counts as pollution (raises Smoke meter 1.5× sequestration-negative). |

**Canopy overlay stamp caching:** each strain's static canopy is cached per stage size (5 stage sizes × 10 strains = 50 stamps ≤ 76×76 px). Only the animated parts (spore twinkles, ember flicker, sway) draw per-frame — all are ≤ 14 primitives each. Budget: 40 trees on screen worst case ≈ 40 stamps + ~120 tiny primitives ≈ well under 2 ms/frame.

**Bramble mutation tell (loop2 mandate, "audible crack-hiss + purple-black shift visible at range"):** on mutation event, a one-shot 400 ms overlay: canopy cross-fades old→`#4a148c` (two stamps alpha-lerped), plus 6 `crackle` particles in `#7b2fbf`.

---

### 1.3 The 12 Living Cryptids

Cryptids are **roaming, un-campable** entities (loop3 pillar 4). Rendered entirely procedurally. Sizes in px (world units). All have: body stamp (cached), 8-frame procedural animation cycle where noted, 24 px nameplate-style "???" glyph until first sighting (Almanac discovery), and a 1.5px `MOSS` outline ellipse shadow (`rgba(0,0,0,0.25)` filled ellipse under feet, `rx = 0.4·w`).

| # | Cryptid | Size (w×h) | Palette | Body + animation spec |
| :-- | :-- | :-- | :-- | :-- |
| 1 | **Firebird (Zhar-Ptitsa)** | 56×40 | `GOLD`, `EMBER`, `#fff2b3` | **Body:** plump bird silhouette — ellipse body `rx26 ry16` fill `GOLD`; head `arc` r8 at `(body front)` fill `EMBER`; tail: 3 trailing feathers, each quadratic `moveTo(tail) quadraticCurveTo(-30,-6, -56·k, -10·k)` where `k = 0.6..1.0`, stroke `EMBER` 4/3/2 px, `lighter`. **Wings:** 2 arcs `arc(cx,cy,20, π·0.9, π·1.4)` and mirrored, stroke `#fff2b3` 3px, flap by rotating ±25° at `sin(2π·t/0.5)` (2 flaps/s). **Trailing ember ribbons (mandated):** emit 2 `emberRibbon` + 1 `feather` particles per 100 ms behind the bird, each with `vx` slightly randomized; ribbons drift **back and down**, feathers flutter (`flicker: true`). **Aura:** glow(w=6) `GOLD` pulsing `0.5+0.5·sin(2π·t/1.0)` — "one feather can light a whole room." |
| 2 | **Baba Yaga's Walking Hut** | 72×84 | `#8a5a2b`, `#5a3a1a`, `#2e8b57` | **Hut box:** `roundRect(-30,-70,60,46,4)` fill `#8a5a2b`, plank lines 4 horizontal strokes `#5a3a1a` 1px; roof: triangle `(-34,-70)→(0,-90)→(34,-70)` fill `#5a3a1a`; window: `arc(0,-58,6, π, 2π)` fill `#ffb7c5` glow `lighter` (Yaga is home); chimney 2×6 `rect` with 1 `smoke` particle / 1 s. **Chicken-leg animation cycle (8 frames):** two legs, each: hip at `(±16, -24)`; knee and foot solved by simple 2-bone IK toward a walk cycle foot target: `foot_x = hip_x + 10·sin(2π·(t/1.6 + phase))`, `foot_y = max(0, -8·|sin(2π·(t/1.6 + phase))|)`; leg = two strokes `#d4a373` 5px (thigh) and 3px (shin), foot = 3 toes (3 short 2px strokes, splayed 30°). Legs alternate `phase = 0 / 0.5`. **Creak:** hut rotates ±1.5° `sin(2π·t/3.3)` — "creaks in the distance." |
| 3 | **Albino Stag** | 64×64 | `#f5f5f0`, `#e8e8e8`, `#ffd700` | **Body:** ellipse `rx24 ry13` fill `#f5f5f0`; neck quadratic to head; head small ellipse + snout. Legs: 4 spindly 2px `#e8e8e8` lines, walk gait: each leg `rotate` about hip `±18°` at `sin(2π·t/0.8 + i·π/2)` (trot). **Antlers (mandated):** two mirrored branching structures from head: main beam quadratic curve up-back, with 4 tines each (short 2px strokes branching at 45°), stroke `#e8e8e8` 2px with 1px `#ffffff` core `lighter`; small `GOLD` nose dot (guides seekers). Leaves a fading hoofprint: 4 tiny `#e8e8e8` alpha-0.3 dots on ground, life 4 s. |
| 4 | **Golden Beetle Swarm** | 60×36 (swarm bounds) | `GOLD`, `#b8860b` | **Swarm = 9 beetles**, each 8×6 px: ellipse `rx4 ry3` fill `GOLD` stroke `#b8860b` 0.5px, wing-line 1px `#fff2b3` `lighter`. Each beetle position: boid-style offsets around swarm center: `pos_i = center + (r_i·cos(θ_i + t·ω_i), r_i·sin(θ_i + t·ω_i))`, `r_i = 8..28`, `ω_i = 1.5..3 rad/s` (deterministic per-beetle constants — no RNG per frame). Wing shimmer: beetle alpha `0.7+0.3·sin(2π·t/0.15 + i)` (fast flutter). Ground glint trail: 1 `relicGlint` particle / 0.5 s. |
| 5 | **Koschei's Duck** | 40×32 | `#f5f5f0`, `#daa520` | Duck: body ellipse `rx16 ry10` fill `#f5f5f0`; head `arc` r6; bill triangle `EMBER`. It **eats one ley-arc node and flees** (loop2 Chain 1 counter): while fleeing, speed lines: 3 trailing horizontal streaks `stroke rgba(218,165,32,0.4)` 2px behind. Eat animation: bill opens (bill triangle rotates +20°, 150 ms) + 3 `crackle` particles in `GOLD` at the arc node. |
| 6 | **Rusalka** | 36×56 | `#7fd4d9`, `#3a5f4a` | Emerging-from-water pose: torso ellipse fill `#7fd4d9` (translucent `alpha 0.8`), **hair = weeping curves** (same recipe as Strain #3, 7 strands, `#3a5f4a`→`#7fd4d9` gradient strokes 2px, sway). Water line: horizontal `rgba(127,212,217,0.4)` wavy stroke (3 quadratic segments, 2px) at her waist, amplitude 2px, `t/1.2` phase. Sings: `♪` glyph 10px `#7fd4d9` floating up every 4 s (lure). |
| 7 | **Leshy (the fading guardian)** | 80×96 | `MOSS`, `#4a3728`, `#8a9a5b` | Bark-skin giant: body `roundRect(-28,-88,56,72,8)` fill `MOSS`; **lichen beard**: 5 hanging quadratic strands stroke `#8a9a5b` 4px from chin, sway ±3px. Eyes: 2 white 3px dots that **blink** (skip draw 100 ms every 5 s). Antler-crown: 2 branch strokes `#4a3728` 3px. Fading tell: whole-body alpha `0.65 + 0.35·(living tree count in world / baseline)` — he literally dims as Smoke rises (ties to climate state, no new data — reuses existing smoke value). |
| 8 | **Grey Wolf** | 56×32 | `#808080`, `#5a5a5a` | Wolf: body ellipse `rx22 ry11` fill `#808080`; head wedge + ears (2 triangles `#5a5a5a`); tail bushy quadratic stroke 6px. Gallop: legs 4 × 2-segment, `rotate ±30°` at `sin(2π·t/0.45 + i·π/2)` (fast canter). Eyes `EMBER` 1.5px dots (night gleam `lighter`). |
| 9 | **Zmey (three-headed wyrm)** | 96×48 | `#2e5b1f`, `#7cfc00` | Serpentine: body = 5 segment circles r `12→8` fill `#2e5b1f` along a sine path `y = 8·sin(2π·t/2 + i·0.8)` — undulating swim. **3 heads** on neck quadratics at front/up/back angles; head = wedge fill `#2e5b1f`, jaw opens `sin` at 1 Hz, eyes `#7cfc00` 1.5px `lighter`. Breaths 1 `spore`-style `#7cfc00` particle / 2 s. |
| 10 | **Domovoi** | 20×20 | `#d4a373`, `MOSS` | Tiny house-spirit: round head `arc` r7 fill `#d4a373`, beard 2px `MOSS` mini-strands, eyes 1px dots. Sits on top of **your own structures** (only friendly-base decoration). Idle: rocks ±4° `sin(2π·t/2.4)`. |
| 11 | **Vodyanoy** | 40×40 | `#2f6d4f`, `#a8d8ea` | Frog-faced water spirit: squat body ellipse `rx16 ry13` fill `#2f6d4f`, belly `#a8d8ea` ellipse inset; crown of reeds: 3 `MOSS` 2px strokes. Blinks eyes (2 bumps on head). Ripples: expanding `arc` stroke `rgba(168,216,234,0.3)` 1px, r 0→24, 1.2 s loop. |
| 12 | **Sirin (bird-woman)** | 44×52 | `#3a2a5a`, `#7b2fbf` | Ominous songbird-maiden: woman's head + bird body: body ellipse fill `#3a2a5a`, wing arcs stroke `#7b2fbf` 3px (slow flap 0.8 Hz), long tail feathers 3× quadratic `EMBER`-tipped. Halo of dusk: glow(w=4) `#7b2fbf`. Her song = minor-third audio motif (§2.8 optional ambience). Feathers darken the local tint: 6px `rgba(58,42,90,0.15)` radial overlay. |

**Cryptid "???" undiscovered state:** until the local player has *seen* the cryptid within 900 px (Almanac discovery flag), it renders as its cached silhouette in **pure silhouette** (`fill #0e2418`, no accents) — encouraging discovery without spoilers.

**Perf:** all cryptids are viewport-rare (≤ 3 simultaneously by design). Walk/IK math is closed-form (no per-frame allocations; reuse scratch objects). Particle emissions are rate-limited per cryptid as listed.

---

### 1.4 Kinetic / Chain VFX

#### 1.4.1 Flow-State wind ribbon (emerald, Layer 4)
- **Trail:** last 10 positions of the local player (sampled every 50 ms, ring buffer). Draw as a **ribbon polyline**: for each segment `i`, stroke `lineWidth = 6·(1 − i/10)` (tapers with age), color `rgba(46,204,113, 0.35·(1 − i/10))`, `lineCap round`, `lighter`. Segments offset perpendicular by `4·sin(2π·t/0.25 + i·0.6)` — the ribbon *waves* like wind.
- **Budget:** ≤ 30 live `windRibbon` particles additionally (streak style), spawned 1 per 80 ms only while speed > 260 u/s.
- **Entry burst:** on Flow-State entry, 8 `windRibbon` particles burst forward in a 60° cone + one-petal flash (§3.1 of loop2: the chime is audio §2.1).

#### 1.4.2 Ley-Line crackling arc (Chain 1)
- **Idle arc** between two Solar nodes (A→B): 3-segment jagged polyline — midpoint `M = lerp(A,B,0.5)` perturbed perpendicular by `±6·sin(2π·t/0.15)` (fast flicker); the two half-points likewise at 30%/70%. Stroke: `GOLD` 2px core + glow(w=2). Nodes: small `GOLD` filled circles r4 with glow.
- **Crackle:** every 0.4 s ± rand, one segment re-randomizes ±4px and a `crackle` particle spawns at a random vertex.
- **Hop-count intensity:** stroke alpha scales with hop level: hop1 `0.5`, hop2 `0.75`, hop3 `1.0` + double stroke. **Decay is visible δ (loop2 rule):** forked Chain-Lightning forks get progressively thinner: `lineWidth 2 → 1.4 → 0.9` per fork generation, alpha `1.0 → 0.6 → 0.36`.
- **Charge-up tell (pre-Surge):** golden ring at the shrine fills over 2 s (loop2 Chain 2): `arc` from 0→2π·progress, stroke `GOLD` 4px, radius 48.

#### 1.4.3 Domino Timber
- **Telegraph (3 ticks = 100 ms):** trunk creak — the tree rotates away from chop axis by `θ = 6°·(t/0.1)`, with 3 `crackle` particles at the base + a tilting **ground shadow**: ellipse under the fall line, `rx` growing `20→64·fall_progress`, fill `rgba(0,0,0,0.18)`, oriented along fall axis.
- **Fall (0.3 s):** trunk (procedural trunk stamp, stretched 2× length) rotates `θ: 6°→90°` with `easeInQuad` (gravity accel). Fall line = chop direction ±30° (loop2 spec).
- **Impact shockwave:** at ground contact: expanding ellipse ring `r: 0→96` over 250 ms, stroke `#a0522d` 3px, alpha `1−progress`, `lighter`; plus 10 `barkShard` + 6 `wood` particles in a 180° fan along fall axis; screen shake `4px, 180 ms` (existing `particles.shake` path). Dust: 4 `smoke` particles.
- **Chain propagation:** when the trunk hits the next Mature+ tree, that tree instantly enters telegraph state — a visible ripple of creaks down the grove line; each hop's ring is `×0.85` alpha (δ visible).

#### 1.4.4 Axe-Parry
- **White flash frame (1 frame = 16 ms of the 5-tick window):** full local-player sprite overdraw: draw the sprout sprite then a `WHITE_FLASH` fill rect over its bounding box at `alpha 0.85` with `lighter` — a literal photographic flash frame (drop the very next frame; one frame only, never two).
- **Spark star (deflection point):** 4-point star (8 alternating radii `6/1.5 px`, rotated 0°), fill `WHITE_FLASH`, `lighter`, scales `1.0→1.8` over 120 ms while alpha `1→0`. Plus 6 `crackle` particles radially.
- **Deflected projectile trail:** the flipped projectile gets the existing tracer style but in `WHITE_FLASH` with 2× length streak for its first 200 ms — ownership flip must be *unmistakable* (loop2: auto-aim reflection).
- **Fizzle (whiff):** no flash, no star — the normal swing animation only. The reward contrast *is* the timing lesson.

#### 1.4.5 SSS "Leshy's Avatar" aura
- **Body aura:** 3 concentric rotating rune rings around the player: radii 22/28/34 px, each `arc` 300° with 4 gaps (dashes), stroke `GOLD` 2/1.5/1 px, `lighter`, each ring rotating at `±0.5/±0.8/±1.2 rad/s` (alternating directions), alpha pulsing `0.7+0.3·sin(2π·t/1.5)`.
- **Map-wide broadcast tell (Pillar 5):** the SSS player's **minimap dot** gains a `GOLD` pulsing halo (r `3→7`, 1 Hz) — visible to everyone, always. In-viewport: the 3-ring aura + 2 `relicGlint` particles / s orbiting (angular, not radial).
- **Exit:** rings collapse inward over 300 ms (`radii ×(1−progress)`) with a soft chime-down (audio §2.7 tail) — exit is quiet visually except the fade (loop2: "exit is silent except the trail fading").

---

## 2. Procedural WebAudio Synth Recipes (`AudioContext`)

All recipes extend `audio.js`. The existing helpers cover most needs:
- `_osc(type, freq, start, dur, gain, freqEnd)` — exponential freq ramp + exp gain decay to 0.001.
- `_noise(start, dur, gain, filterFreq)` — lowpass-filtered shared white-noise buffer.

**One new helper required** (bandpass + Q for crackle/clang — the lowpass-only `_noise` cannot do this):

```js
// Bandpass variant for metallic clang / lightning crackle.
_noiseBP(start, dur, gain, freq, q = 8, freqEnd = null) {
  if (!this.ctx || !this.enabled) return;
  const src = this.ctx.createBufferSource(); src.buffer = this._noiseBuffer();
  const f = this.ctx.createBiquadFilter();
  f.type = "bandpass"; f.Q.value = q;
  f.frequency.setValueAtTime(freq, start);
  if (freqEnd != null) f.frequency.exponentialRampToValueAtTime(Math.max(1, freqEnd), start + dur);
  const g = this.ctx.createGain();
  g.gain.setValueAtTime(gain, start);
  g.gain.exponentialRampToValueAtTime(0.001, start + dur);
  src.connect(f).connect(g).connect(this.master);
  const off = Math.random() * Math.max(0, 0.5 - dur);
  src.start(start, off, dur); src.stop(start + dur);
}
```

Times below in **ms** (converted to s in the code snippets, matching the existing seconds convention). All cues route through `master` (existing 0.35 gain + compressor, ratio 6) — no clipping risk when several cues overlap.

### 2.1 Perfect Bloom — harmonic bell chime
*Feel: pure, "one petal flash" reward — must cut through combat mix without loudness.*

Two detuned sine partials (bell inharmonicity) + a soft 5th pedal, ~700 ms total:

```js
case "bloom":
  // Fundamental (E6) + slightly detuned partial (×2.76 inharmonic ratio = bell)
  this._osc("sine", 1318.5,      t,       0.55, 0.28);            // E6 fundamental, 550 ms
  this._osc("sine", 1318.5*2.76, t,       0.30, 0.10);            // inharmonic partial, 300 ms
  this._osc("sine", 1975.5,      t + 0.05, 0.45, 0.16, 1975.5);  // B6 (perfect 5th above) pedal, 450 ms
  this._noiseBP(t, 0.04, 0.08, 4000, 12);                          // attack "ting" transient, 40 ms
```
| Parameter | Value |
| :-- | :-- |
| Oscillator types | `sine` ×3 + bandpass noise transient |
| Frequencies | 1318.5 Hz (E6), 3639 Hz (×2.76), 1975.5 Hz (B6) |
| Freq ramps | none (static — bells do not glide) |
| Filter | bandpass 4000 Hz, Q 12, 40 ms |
| Durations | 550 / 300 / 450 / 40 ms; entry offset +50 ms on the pedal |
| Gains | 0.28 / 0.10 / 0.16 / 0.08 |

### 2.2 Axe-Parry — metallic clang + pitch-shifted deflection whoosh
*Feel: "CLANG—fyoo": instantaneous metal ring, then the stolen projectile leaves.*

```js
case "parry":
  // (a) Metallic clang: two inharmonic bandpass noise hits + square ring
  this._noiseBP(t,           0.06, 0.55, 2600, 14);   // strike, 60 ms
  this._noiseBP(t + 0.02,    0.10, 0.30, 3600, 18);   // ring body, 100 ms, 20 ms offset
  this._osc("square", 1450,  t,       0.12, 0.20, 1420); // metallic ring, slight droop
  // (b) Deflection whoosh: pitch-shifted (rising) filtered noise 140→2400 Hz
  this._noiseBP(t + 0.06, 0.28, 0.40, 500, 2.5, 3200); // wide-Q sweep = doppler-ish rise
  // (c) Return "ping" as the flipped projectile launches
  this._osc("sine", 880, t + 0.10, 0.14, 0.14, 1244.5); // A5→D#6 up-gliss, 140 ms
```
| Parameter | Value |
| :-- | :-- |
| Types | bandpass noise ×3 (Q 14 / 18 / 2.5), `square`, `sine` |
| Center freqs | 2600, 3600, 500→3200 (sweep), 1450, 880→1244.5 |
| Durations | 60 / 100 / 280 / 120 / 140 ms |
| Sequence | clang at 0 ms → whoosh at +60 ms → ping at +100 ms (total ≈ 380 ms) |
| Whiff variant | play existing `chop` cue only — reward contrast (matches §1.4.4) |

### 2.3 Knock-Surf — Doppler wind-rush
*Feel: a passing train of air — pitch **falls** (approach→pass), body lows under it.*

```js
case "surf":
  // Doppler core: bandpass noise sweeping DOWN 2200→400 Hz over 400 ms (the pass-by)
  this._noiseBP(t, 0.40, 0.50, 2200, 3, 400);
  // Air body: lowpassed noise pillow
  this._noise(t, 0.35, 0.35, 700);
  // Sub "whump" at the moment of pass
  this._osc("sine", 160, t, 0.20, 0.30, 70);
  // Shear shimmer at the tail
  this._osc("triangle", 2400, t + 0.25, 0.12, 0.08, 900);
```
| Parameter | Value |
| :-- | :-- |
| Types | bandpass noise (Q 3) sweeping 2200→400 Hz, lowpass noise 700 Hz, `sine` 160→70 Hz, `triangle` 2400→900 |
| Durations | 400 / 350 / 200 / 120 ms |
| Total | ≈ 400 ms; sub-whump centered at t+0 |

### 2.4 Chain Lightning — crackle burst (filtered noise + pitch-stepped saw)
*Feel: dry, aggressive electric snap; each fork is one pitch step down (audible δ, loop2 mandate).*

```js
case "chainlightning":
  // (a) Crackle: 3 staggered high-Q noise ticks (the "crackle")
  [0, 0.03, 0.07].forEach((o, i) => this._noiseBP(t + o, 0.05, 0.45 - i * 0.1, 5200 - i * 1400, 16));
  // (b) Pitch-stepped saw: a descending minor-ish ladder per fork generation
  [1800, 1350, 1012].forEach((f, i) =>
    this._osc("sawtooth", f, t + 0.02 + i * 0.06, 0.09, 0.16, f * 0.6));
  // (c) Sub thump for the hit
  this._osc("sine", 90, t + 0.06, 0.16, 0.28, 45);
```
| Parameter | Value |
| :-- | :-- |
| Crackle | 3 × bandpass noise, centers 5200/3800/2400 Hz, Q 16, 50 ms each, offsets 0/30/70 ms |
| Saw ladder | 1800 → 1350 → 1012 Hz (×0.75 per step), each 90 ms, ramping down to ×0.6 of start |
| Sub | 90→45 Hz, 160 ms |
| Fork generations | if a fork event carries generation `g`, multiply saw start-freq by `0.75^g` and gain by `0.8^g` at the call site (audio decays like the visual δ) |

### 2.5 Relic Discovery / Almanac Unlock — Slavic minor-to-major arpeggio
*Feel: the folklore "turned-major" lift — starts dark (Koschei's world), resolves bright (Leshy's).*

D minor → D major resolution (D–F–A → D–F♯–A), triangle waves, ~1.1 s:

```js
case "relic":
  // D minor triad rise (dark): D4, F4, A4
  [293.66, 349.23, 440.00].forEach((f, i) =>
    this._osc("triangle", f, t + i * 0.09, 0.28, 0.20));
  // The "turn": F -> F# pivot + bright D major resolve (D5, F#5, A5)
  this._osc("triangle", 369.99, t + 0.30, 0.22, 0.16);          // F#4 pivot, 220 ms
  [587.33, 739.99, 880.00].forEach((f, i) =>
    this._osc("triangle", f, t + 0.42 + i * 0.09, 0.34, 0.22)); // D5 F#5 A5
  this._osc("sine", 1174.66, t + 0.72, 0.40, 0.10);             // D6 sparkle tail, 400 ms
  this._noiseBP(t + 0.42, 0.06, 0.06, 6000, 12);                // resolve "shimmer" tick
```
| Parameter | Value |
| :-- | :-- |
| Type | `triangle` ×7, `sine` ×1, bandpass tick (6000 Hz, Q 12) |
| Note ladder (Hz) | 293.66, 349.23, 440 → 369.99 → 587.33, 739.99, 880 → 1174.66 |
| Note spacing | 90 ms (minor rise), pivot at +300 ms, 90 ms (major rise), tail at +720 ms |
| Durations | 280 / 220 / 340 / 400 ms |
| Almanac variant | same cue at `gain ×0.8` + one extra `sine 146.83` (D3) pedal for gravitas |

### 2.6 Firebird Cry
*Feel: a lone golden animal across the map — an upward keening glissando with avian vibrato.*

```js
case "firebird":
  // Keen: saw gliss 600->1900 Hz with vibrato simulated by a fast second osc detune-swept
  this._osc("sawtooth", 620, t, 0.55, 0.18, 1900);
  this._osc("sawtooth", 626, t, 0.55, 0.12, 1938);  // +6 Hz detune pair = slow beat "vibrato"
  // Echo call (the reply from far away): quieter, higher, delayed
  this._osc("triangle", 1240, t + 0.65, 0.40, 0.10, 2100);
  // Ember breath underneath
  this._noiseBP(t, 0.30, 0.10, 1800, 2, 800);
```
| Parameter | Value |
| :-- | :-- |
| Types | `sawtooth` detuned pair (620/626 → 1900/1938 Hz), `triangle` echo 1240→2100 Hz |
| Vibrato | 6 Hz beat from the detune pair (no LFO node needed — matches zero-new-infrastructure style) |
| Durations | 550 / 400 / 300 ms; echo offset +650 ms |
| Spatialization | call site plays this at distance-attenuated gain: `gain × clamp(1 − dist/2000, 0.15, 1)` |

### 2.7 SSS Rank Fanfare — "Leshy's Avatar"
*Feel: map-wide ascension — massive but brief; three stacked fifths + shimmer, with a quiet collapse tail on exit.*

```js
case "sss":
  // Ascending stacked fifths: D3->A3->D4->A4->D5, saw+triangle layered, 90 ms steps
  [146.83, 220.00, 293.66, 440.00, 587.33].forEach((f, i) => {
    this._osc("sawtooth", f,  t + i * 0.09, 0.30, 0.18);
    this._osc("triangle", f * 2, t + i * 0.09, 0.24, 0.12);
  });
  // Shimmer burst on the arrival note
  this._noiseBP(t + 0.45, 0.08, 0.20, 7000, 10);
  this._osc("sine", 2349.3, t + 0.45, 0.50, 0.10);            // D7 bell tail, 500 ms
  // God-tier sub swell under everything
  this._osc("sine", 73.42, t, 0.80, 0.32, 58.27);             // D2 -> A#1, 800 ms
```
| Parameter | Value |
| :-- | :-- |
| Types | `sawtooth`+`triangle` per note, `sine` ×2, bandpass 7000 Hz Q 10 |
| Notes (Hz) | 146.83, 220, 293.66, 440, 587.33 (D3 A3 D4 A4 D5) + 2349.3 (D7) + 73.42 sub |
| Spacing / durations | 90 ms steps × 300 ms notes; shimmer + bell at +450 ms; sub swell 800 ms |
| **Exit cue** (`"sss_end"`) | `this._osc("triangle", 587.33, t, 0.30, 0.12, 293.66); this._osc("sine", 293.66, t + 0.2, 0.4, 0.10, 146.83);` — the fanfare in reverse, quieter (gain ≤ 0.12): "ascension collapsing" |

### 2.8 Supporting micro-cues (Loop 3 glue)
| Cue | Recipe (exact) | Trigger |
| :-- | :-- | :-- |
| `domino_creak` | `_noiseBP(t, 0.12, 0.30, 700, 6, 400)` + `_osc("square", 120, t, 0.10, 0.15, 90)` | 3-tick telegraph |
| `domino_impact` | `_noise(t, 0.25, 0.60, 500)` + `_osc("sine", 70, t, 0.30, 0.40, 34)` + `_noiseBP(t + 0.02, 0.08, 0.30, 2000, 4)` | trunk hits ground (shake-synced) |
| `mutation_hiss` | `_noiseBP(t, 0.30, 0.25, 2400, 9, 900)` + `_osc("sawtooth", 160, t, 0.18, 0.10, 60)` | Bramble mutation crack-hiss (loop2 tell) |
| `relic_drop` | `_osc("triangle", 392.00, t, 0.18, 0.20, 261.63)` (G4→C4 "thunk") + `_noise(t, 0.08, 0.18, 1200)` | relic drops on death (hot-potato tell) |
| `cryptid_cry` | Sirin motif: `_osc("triangle", 440, t, 0.3, 0.12, 415.3)` then `_osc("triangle", 523.25, t + 0.35, 0.4, 0.10, 493.88)` — two falling minor-3rds (A4→G#4, C5→B4) | rare ambient |

---

## 3. Integration Map (which file, which hook)

| Asset family | Renderer | Particles | HUD/DOM | Audio |
| :-- | :-- | :-- | :-- | :-- |
| Relic badges + drop aura | `renderer.js` `_relicAtlas` stamps + §1.0 aura in entity pass | `relicGlint`, `smoke` (cursed) | `hud.js` `relicSvgPaths` for tooltips/kill-feed; Almanac modal (modals.js) | `relic`, `relic_drop` |
| Tree strains | strain overlay stamps in tree draw path | `spore`, `emberRibbon`, `paleBirch`, `relicGlint`, `smoke` | side-box tooltip strain names | `mutation_hiss` |
| Cryptids | new cryptid draw branch in `_entities` (silhouette until discovered) | per-cryptid rates (§1.3) | Almanac discovery entries (SVG) | `firebird`, `cryptid_cry` |
| Flow-State ribbon | ring-buffer polyline in local-player overlay | `windRibbon` (≤30) | combo-rank badge (loop2 §1 HUD) | `bloom` on entry (existing chime layered) |
| Ley-Line arcs | node-pair polyline + node dots | `crackle` | minimap ley overlay (minimap.js layer) | `chainlightning` (forks) |
| Domino Timber | telegraph rotation + shadow + falling trunk + shockwave | `barkShard`, `wood`, `smoke`, shake | — | `domino_creak`, `domino_impact` |
| Axe-Parry | 1-frame white flash + spark star + white tracer | `crackle` | — | `parry` |
| SSS aura | 3 rotating rune rings + minimap halo | `relicGlint` (orbital) | broadcast in kill/event feed | `sss`, `sss_end` |

**Verification hooks** (to be wired when Loop 3 server lands): every cue call already flows through `T.recordAudioCue` for telemetry; add cue names above to the allowlist so the headless playtest harness can assert they fire.

## 4. Performance Budget Summary (60 FPS contract)
- Cached stamps: 16 relic + 50 strain-stage + 12 cryptid ≈ < 300 KB GPU, built lazily on first draw.
- Per-frame worst case (3 cryptids + 40 strained trees + 1 ley grid + SSS + ribbon): ≈ 500 path primitives + ≤ 60 live new-style particles — profiled target **< 3 ms/frame** on the headless 1280×720 Chromium rig.
- Zero allocations per frame in hot paths (ring buffers, scratch vec objects, cached gradients per accent color where possible).
- No `shadowBlur`, no per-frame `createRadialGradient` for static glows (only the ≤3 visible relic drops), no full-screen `lighter`.
