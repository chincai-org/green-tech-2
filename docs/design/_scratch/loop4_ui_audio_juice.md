# Loop 4 Scratch — Diegetic HUD, Tactile Juice & Secret-Depth Onboarding

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 4 (UI/UX & Game-Feel "Juice") — scratch input for the final DESIGN.md game-feel sections
**Status:** Draft
**Role:** Senior UI/UX & Game-Feel Designer
**Reads as prerequisites:** `DESIGN.md` §1 (legacy HUD layout) & §2 (climate loops), `client/index.html`, `client/style.css`, `client/js/{intro,hud,audio,particles,renderer,main}.js`, Loop 2 scratch (`loop2_competitive_mastery.md` §1 combo ranks, `loop2_kinetic_combat.md` §1.5/§3.2/§3.3 Wall-Slam / Axe-Parry / Domino Timber), Loop 3 scratch (`loop3_relics_and_strains.md` §1.0 relic frame, `loop3_cryptids_and_almanac.md` §B Almanac).

**Design law for this whole document — the Zero-Overlap & Never-Obscure rule:**
> Every new HUD element must (a) occupy a bounding box with **zero collision** against the 9 gate-protected HUD elements at 1280×720 (`.bars`, `#controls-guide`, `.health-bars`, `#inventory-container`, `#side-box-container`, `#leaderboard-panel`, `#minimap-container`, `#menu-button`, `#account-badge`), (b) be `pointer-events: none` unless it is genuinely interactive, and (c) never occlude the Sprout or a 112px radius around the screen-center crosshair. Juice is a spice, not a fog.

All pixel math below is derived from the *actual* computed layout of `client/style.css` at 1280×720, not from imagination. A verification table is at §1.5.

---

## 1. Diegetic HUD Feedback (Zero-Overlap at 1280×720)

### 1.1 Eco-Combo Badge — `#combo-badge` (bottom-right corner)

The visible tip of the hidden style layer (`loop2_competitive_mastery.md` §1): ranks `D → C → B → A → S → SSS`, shown only from **B upward** (the sim already computes `chain_count` / multiplier; D and C are deliberately invisible so a casual's two chops never light anything up — Pillar: "mastery is invisible until it detonates").

| Field | Spec |
| :--- | :--- |
| **DOM** | One `<div id="combo-badge" class="combo-badge hidden">` appended after `#minimap-container` in `index.html`. Children: `<span class="combo-rank">` (the letter), `<span class="combo-mult">` (live `×2.20`), `<div class="combo-timer">` (2px draining bar, `6.0s` chain window, driven from the snapshot combo field each frame — no interpolation guessing). |
| **Geometry (1280×720)** | `position: absolute; right: 190px; bottom: 10px; width: 140px; height: 44px;` → rect `x 950..1090, y 666..710`. This is the corner zone already blessed by `loop2_competitive_mastery.md` §1.4 ("the only HUD quadrant with no existing element"): the minimap begins at `x ≥ 1103`, the hotbar ends at `x ≤ 810` (see §1.5). |
| **Fades in "sleekly"** | `B`: opacity `0 → 0.92` over `300ms` with `translateY(8px → 0)` ease-out and a single soft blip (`_osc("sine", 660→880, 0.12s, 0.06)`, −6 dB under the SFX level — matching the A-rank chime spec in loop2 §1.2). Rank *upgrades* (B→A→S→SSS) replay the slide with a rank-tinted flash; rank *decay* to B stays put; window expiry fades out over `250ms` and removes the element from layout (`visibility:hidden`, keeps the box reserved so it never reflows neighbors). |
| **Rank styling** | `B` bronze `#cd7f32` · `A` silver `#d9dde6` · `S` gold `#ffd700` + one rotating 4-pointed sparkle · `SSS` ember `#ff7b25` with a `0.8s` double-pulse loop and the emerald feet-ring on the Sprout (loop2 §1.4) rendered in canvas, not DOM. All badges share the existing HUD skin: `background: hsla(0,0%,0%,0.68)`, 1px `rgba(255,255,255,0.25)` border, `border-radius: 10px`, `#ffd700` rank glyph, peachpuff multiplier text — visually a native sibling of `.credits-pill` / `.feed-line`, not a new UI language. |
| **Interaction** | `pointer-events: none` entirely (ranks are read-only). On `SSS` only: 1px gold border "breathe" (`box-shadow` pulse `0 0 10px rgba(255,215,0,0.35)`) — the self-endangering tell (Pillar 5) that pairs with the kill-feed broadcast. |
| **Data source** | Server-authoritative combo rank already planned as 1 byte in the local player's snapshot (loop2 §5). Client never computes rank — it only *performs* it. Anti-cheat intact. |

**Hidden at D/C — rationale:** the badge appearing at all *is* the reward for the third distinct verb. Below B the multiplier still silently applies to XP/credit ticks (loop2 §1.3), so discovery moment is: *"wait, why did that harvest give 130%?"* → next chain lights the badge. Discovery, not instruction.

### 1.2 Active Relic Slot — `#relic-slot` (beside the health/XP cluster)

Leshy's Curiosities (Loop 3, 1-slot relics) need exactly one always-visible home so a player *never forgets they are carrying a cursed bargain* (Pillar 5's visible-tell law).

| Field | Spec |
| :--- | :--- |
| **DOM** | `<div id="relic-slot" class="relic-slot hidden" data-tip="...">` with one 36×36 inner `<div class="relic-icon">` (a crisp hand-authored SVG per relic, drawn to the same 64×64 viewBox grid the hotbar icons use), a 16×16 rarity pip (silver / gold-violet / ember, matching loop3 rarity glows), and a 12×10 `Q` hotkey badge in the existing `.hotkey-badge` style. |
| **Geometry (1280×720)** | `position: absolute; left: 302px; bottom: 66px; width: 36px; height: 36px;` → rect `x 302..338, y 618..654`. Sits flush right of the `.health-bars` block (which ends at `x = 10 + 280 = 290`), aligned with the XP bar's vertical band. Bottom offset `66px` keeps it above the hotbar's hover-scale bloom (slots scale `1.2` on hover → a hovered slot 1 grows upward/rightward ~7px; `y 618` top edge clears it by > 40px; horizontally it is 130px left of the hotbar's first slot at `x ≈ 470`). |
| **States** | **Empty:** hidden (no ghost slot — the slot's *absence* is diegetic: you don't know you can hold a relic until one drops, another discovery beat). **Carrying:** slides in (`translateX(-6px) → 0`, 200ms) with the relic icon and a rarity-glow `box-shadow`. **Cursed carrying:** the pip gains a slow red thread animation (a 1px `#ff4757` line animating around the border, the Koschei needle tell) — the curse is legible at a glance without reading anything. |
| **Hover tooltip** | Reuse the exact `data-tip` CSS pattern proven on `.small-image-container[data-tip]::after` (right-side anchored, `hsla(0,0%,0%,0.92)` panel, `0.68rem` text, 150ms delayed fade). Content: relic name, one-line rule-bend, and — for cursed relics — the bargain price in ember-red plus `Break: hold Q 2.0s`. |
| **Keybind `[Q]`** | Tap `Q` → instant drop (non-cursed): icon ejects with a small world-space arc to the player's feet (canvas particle, not DOM). **Hold `Q` 2.0s → "Break the Bargain"** on cursed relics (loop3 §1.0 contract): the badge fills a radial sweep overlay over 36×36 (conic-gradient mask), the player is rooted server-side, any damage interrupts (sweep resets with a glass-crack SFX). `Q` is added to the `#controls-guide` string only as `Q Relic` appended after `[Space]` — the guide capsule stays under its 540px `max-width` at 1280 (`width: max-content` measured ≈ 470px → safe; truncation guard: if `scrollWidth > max-width` the label drops to the compact form `Q Rlc`, tested in the HUD-overlap audit). |
| **Interaction** | `pointer-events: auto` on the icon only (tooltip + click-to-drop equivalent of `Q`). Nothing else. |

### 1.3 Almanac & Relic Discovery Toast — `#discovery-toast` (top-center, non-blocking)

When any of the 48 Almanac entries (loop3 §B) or a relic first enters a player's possession, Leshy "writes it down."

| Field | Spec |
| :--- | :--- |
| **DOM** | `<div id="discovery-toast" class="discovery-toast hidden">` containing an entry-type glyph (📖 Almanac / 🪶 relic), a `<b>` name, and a one-line flavor quip in Leshy's dry voice (e.g. *"Zhar-Ptitsa's feather. The fire remembers you."*). |
| **Geometry (1280×720)** | `position: absolute; top: 138px; left: 50%; transform: translateX(-50%); width: min(420px, 40vw); pointer-events: none;` → rect ≈ `x 430..850, y 138..172`. This is the **only** horizontal band between `#climate-banner` (ends `y ≈ 132`, top `12.5vh` + content) and open canvas: `#controls-guide` (y 8..~55) and `#boss-hp-banner` (y 47..~88) both sit above; `#kill-feed` lives at `left: 12px` with `max-width: 22rem` → `x ≤ 364`, so the centered toast never touches it. |
| **Animation** | Slide-down `translateY(-12px → 0)` + fade over `200ms` ease-out; holds `3.0s` exactly (task-mandated duration); fades `300ms`. **Queue, never stack:** if a second discovery fires mid-toast it is queued and shown next (max queue 3, overflow silently dropped — a triple cryptid encounter must not spam). Toast timer is *wall-clock*, not sim-tick, so a 2-second client hitch cannot eat the discovery. |
| **Tone rule** | Never gamey-nagging: no "+10 XP for finding!" text, no progress bar, no "7/48 entries" counter. Just Leshy's quill. The *Almanac itself* (menu modal tab) holds the counters; the toast is pure flavor + curiosity bait. |
| **pointer-events** | `none` — mandated. The toast can visually pass over nothing interactive (band is empty), and even mid-slide it cannot swallow a click. |

### 1.4 Kill-Feed Wit & Chain Callouts

Extends the existing `#kill-feed` / `hud._pushKillLine` pipeline (server still sends `killer/victim/cause`; the *wit* is client-side string selection keyed off `cause` — zero protocol change, `cause` already flows through).

| Field | Spec |
| :--- | :--- |
| **Cause → verb table** | Client map `CAUSE_VERB = { LaserSurf: "surfed a Police laser into", Domino: "dropped an oak on", WallSlam: "wall-slammed", Snare: "let the brambles have", Fever: "overcooked", Parry: "deflected fate onto", … }` with 2–3 variants each, picked by a *client-side* PRNG (not sim RNG — no determinism impact; it is presentational text). Example output: `🌿 SPROUT_X surfed a Police laser into Bramble_Y!` exactly as the task brief phrases it. Unknown `cause` falls back to the current `"eliminated (cause)"` string — graceful for old events. |
| **XSS safety** | All names still pass through the existing `escapeHtml` in `hud.js:34` before `innerHTML` — the wit layer composes *after* escaping, template literals only around pre-escaped tokens. (Hard rule: the escape call stays between the wire and the DOM.) |
| **Chain callouts** | On a local-player **rank-up event** (B→A→S→SSS) a `feed-line notice-line` in `#40E0D0` (existing style) fires *locally only*: `✦ A-RANK — 4 distinct verbs, ×1.60`. On SSS the server broadcast already produces the map-wide line (loop2 §1.5, capped 3/match) — the client just styles it gold. No new feed element, no geometry change, `#kill-feed`'s existing 6-line / 6s cull is untouched. |
| **Anti-spam** | Wit lines only for *chained* kills (victim died to a cause in the verb table); plain kills keep the plain string. The feed stays readable at boss-wave chaos — wit is seasoning, volume stays constant. |

### 1.5 Zero-Overlap Verification Table (1280×720, from `style.css` computed values)

Existing protected rects (measured): `.bars` x 10..320, y 8..~130 · `#controls-guide` x ~370..910, y 8..~55 · `.health-bars` x 10..290, y ~590..710 · `#inventory-container` x ~470..810, y ~630..710 · `#side-box-container` right edge strip x ~1240..1280 (closed) / panel x ~980..1280, y 272..~540 (open) · `#leaderboard-panel` x 1065..1270, y 54..262 · `#minimap-container` x 1103..1268, y 545..710 · `#menu-button` x 1230..1270, y 8..48 · `#account-badge` x ~1070..1222, y 14..~32.

| New element | Rect | Nearest protected neighbor (gap) | Overlap |
| :--- | :--- | :--- | :--- |
| `#combo-badge` | x 950..1090, y 666..710 | minimap x1103 (gap 13px); hotbar x≤810 (gap 140px) | **none** |
| `#relic-slot` | x 302..338, y 618..654 | health-bars x≤290 (gap 12px); hotbar x≥470 (gap 132px) | **none** |
| `#discovery-toast` | x 430..850, y 138..172 | climate-banner y≤~132 (gap 6px, transient banner); kill-feed x≤364 (gap 66px) | **none** |
| kill-feed wit | reuses `#kill-feed` rect | unchanged | **none** |

Runtime guard: add the three new IDs to the playtest harness HUD audit list so the gate asserts these boxes *stay* clear after implementation (cheap insurance against future CSS drift — the gate already measures the 9, this makes it 12).

---

## 2. Tactile Hit-Stop, Screen Shake & Camera Juice Choreography

The client already owns a pooled `ParticleSystem` with `triggerShake(intensity, duration)` + decaying `shakeOffset()`, `renderer.draw(state, particles, shake)` applying camera-space shake, and `AudioEngine` with a master gain + `-14dB / 6:1` compressor. This section choreographs them into one **`JuiceDirector`** (a small module in `client/js/` that main.js calls with event payloads) so effects stack coherently instead of fighting.

**Master law — hit-stop is client-side only.** The sim never pauses (30 TPS determinism, netcode prediction untouched). Hit-stop freezes *visual time*: the interpolation clock, particle `update(dt)`, and floating-text ascent receive `dt × 0.0` for N frames while the WebSocket snapshot buffer keeps filling — resume interpolates smoothly across the freeze (rubber-band telemetry invariant `postStopSlidebackPx ≤ 6.0` re-verified: frozen render + buffered snapshots resume with ≤ 1 frame of catch-up; this is the same prediction/interpolation path the gate already measures, so it is provable, not hopeful).

### 2.1 The Event Choreography Table (all values at 60 FPS render)

| Event | Hit-stop | Camera punch | Flash / chromatic | Audio duck | Particles |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Axe-Parry connect** (deflect lands, `loop2_kinetic` §3.2) | **3 frames** (50ms) | directional punch: 6px *toward* the deflected projectile's origin (not radial — reads as "you threw it back") | 1-frame white flash on the deflect point only (24px radial `rgba(255,255,255,0.9)`), no chromatic | master duck to `0.22` for 80ms, parry "ting" rides the duck (2 harmonics `1320Hz` + `1980Hz`, 60ms, so the *silence frames the ring*) | 8 `spark` + 1 ring |
| **Wall-Slam crit** (impact ≥ 240 u/s, §1.5) | **4 frames** (66ms) | 8px directional punch along the victim's final velocity vector + existing `triggerShake(7, 0.25)` layered after | 2-frame `#ffd700`→transparent vignette pulse on the impact tile + 2px RGB split (`ctx.filter` unavailable cheaply → emulate chromatic by re-drawing the Sprout sprite thrice with `globalCompositeOperation: "lighter"` offset ±2px in red/cyan, only on the slammed entity) | duck to `0.25` for 100ms with a single low `thud` (sine 80→40Hz, 120ms) | 12 `wood`/`spark` burst, dust ring |
| **Domino Timber crush** (trunk lands on entity, §3.3) | **2 frames** (33ms) *per hop*, max 2 hit-stops per chain (a 6-tree domino must stay fluid, not strobe) | escalating: hop 1 = `triggerShake(4, 0.15)`, hop 2+ = `triggerShake(7, 0.22)` with vertical bias (world feels it drop) | 1-frame darkening (`rgba(0,0,0,0.25)` full-canvas, 16ms — the forest flinches) | *no* duck (rhythm matters more than crunch here); instead pitch-drop the existing chop cue −300Hz per hop | `leaf` + `wood` bursts at each crush point, trailing the fall line |
| **Combo rank-up (B→A→S→SSS)** | none (ranks never steal control) | none | SSS only: 1-frame gold border flash on `#combo-badge` (DOM, not canvas) | A: soft chime −6dB (loop2 §1.2, already specified); SSS: chime + short 150ms duck to `0.35` for the broadcast beat | S: emerald feet-ring (canvas); SSS: 16 `spark` spiral |
| **Boss first-hit / phase** | 3 frames | `triggerShake(10, 0.5)` (existing boss_alert path) | 1-frame red edge vignette | duck to `0.20` for 200ms under the existing boss horn | existing burst |
| **Relic pickup / Bargain-Break** | 2 frames on break only | none (still rooted; camera must not lie about movement) | break: 1-frame shatter-glass white + 6 shard particles | pickup: rarity-tuned arpeggio (Rare 2-note, Epic 3-note, Legendary 4-note, each +1 semitone stack — the *sound* teaches rarity); break: glass noise burst through the existing `_noise` helper | gold floating text per `LORE.md` §3 shared juice (loop3 §1.0) |

**Why 2–4 frames and not more:** at 60 FPS, 3 frames = 50ms — below conscious perception threshold (~70ms) but above the "did the world skip?" threshold (~30ms). That window is what reads as *crunch*. 5+ frames on parries would start eating real input timing (a parry chain of 2 within 300ms would eat 10 frames of reaction time and *punish* mastery — the opposite of the design intent). The 2/3/4 split also creates a tactile hierarchy: parry (precision) < slam (power) — players can *feel the difference* between techs without reading anything.

### 2.2 Stacking & budget rules (the "without ever obscuring" contract)

1. **One hit-stop at a time.** The `JuiceDirector` keeps a single `freezeFrames` counter: a new event during a freeze adds *at most* `+1` frame (co-occurrence like Parry→instant Slam chains get 4 frames total, not 7). A hard cap of **4 frames per 300ms rolling window** — bosses slamming during acid rain cannot strobe the client.
2. **Screen-center exemption.** All chromatic/flash overlays are exempted from a 112px radius around the rendered player position (clipped via canvas `save/clip` on the punch rect): your own Sprout stays pixel-crisp during your own combos. This is the literal implementation of "crunchy without ever obscuring gameplay."
3. **Shake budget.** Total concurrent shake amplitude (existing `triggerShake` takes max-intensity; extend it to also *sum* amplitudes up to a 12px clamp with the directional punch applied additively in `renderer.draw`). The existing decay curve stays. 12px at 64px/tile is < 0.2 tiles — readable grid, felt impact.
4. **Audio duck discipline.** Ducking never goes below `0.20` master (the ambient pad at `0.05` stays audible — silence would read as a bug), never lasts > 200ms, and the compressor (already `-14dB/6:1`) guarantees the post-duck SFX tail doesn't spike. Duck ramps use the same `linearRampToValueAtTime` pattern as `_startAmbient` — no zipper noise.
5. **Accessibility escape hatch.** A `Reduced Juice` toggle (persisted `localStorage`) halves hit-stop (1/2 frames), clamps shake to 4px, disables chromatic splits, keeps rank chimes — motion-sensitive players keep *all* information, lose only the violence.

### 2.3 Camera punch implementation note (directional, additive)

Current `shakeOffset()` is symmetric random. The `JuiceDirector` adds `punch = {x, y, life}` — a fixed directional offset decaying `life: 0.3 → 0` over 180ms with `easeOutCubic`, added to the shake vector in `renderer.draw`'s camera translate. Direction = normalized vector from player toward the event (parry: toward projectile origin; slam: along victim velocity; domino: downward bias). Cost: 2 additions per frame. The interpolation module is untouched (punch is render-space only — `[NETCODE_BUG]` invariant safe by construction).

---

## 3. 3-Second Onboarding Meets Secret Depth

### 3.1 The intro card stays ultra-minimal (the existing `intro.js` contract is law)

`client/js/intro.js` already achieves the 3-second promise: one card, 3 steps, dismisses on the *first meaningful keystroke without swallowing it* (no `stopPropagation`/`preventDefault` — the WASD press that closes the card also moves the Sprout). **No additions to the card.** No "press Q for relics", no combo tutorial, no chain diagrams. The moment the card lists a secret, it stops being secret (Pillar 5: mastery is invisible until it detonates — the onboarding must not detonate it early).

The only permitted edit: the step-1 line's existing `[?] STUMPS` teaser already sells the mystery; keep it. The card remains one screen of "chop → build → survive", ≤ 10s auto-dismiss, `localStorage` once-per-browser.

### 3.2 Environmental cues that invite experimentation (post-dismissal, all world-space)

The invite is *staged* by playtime, all diegetic, all optional:

| Cue | Trigger | What it whispers |
| :--- | :--- | :--- |
| **Floating "PERFECT!" chime** | First Axe-Parry / first perfect plant-buffer (`loop2_kinetic` §2 plant buffer resolving inside its 6-frame window) — on *success*, never before | A gold `addFloatingText("PERFECT!", "#ffd700")` 1.2× scale + a single 880→1320Hz two-note sparkle, ducked mix slot. The player did a thing they didn't know was a thing; the game *noted it*, explained nothing. That gap is the curiosity engine. Frequency cap: first 5 per match, then it fades to a subtler "+" tick — reward novelty, not grind. |
| **Glowing ley-lines** | TECH-1 solar grid aura (loop2 §1.2's ley-line lattice) renders as a faint blue-white pulse along the actual aura path, brightness +50% for the 3s after a chain verb lands near it | "The ground itself is a mechanic." Veterans read it as the snare-reveal ping it is; new players read it as "the forest has wires?" — both correct. |
| **Golden relic pulses** | A ground-dropped relic emits a slow 1.6s golden pulse ring (visible ~9 tiles, minimap ping on first drop only) | The *absence* of instruction is the hook: no tooltip on the ground item, no "press E to pick up" prompt — the player walks over it, the `#relic-slot` slides in, the discovery toast quips, and the tooltip tells them what they just did. Pick up first, understand second — Baba Yaga's door-opening etiquette. |
| **Almanac ambient marks** | Stump mystery jackpots / cryptid encounters already produce their own stagecraft (Loop 3); the client adds one shared tell — a single feather-shaped sparkle in the corner of the kill-feed notice line | The Almanac's presence is *felt* (things get written down) before it is *found* (menu tab). Opening the Almanac tab is always the player's idea. |

### 3.3 Depth reveal ladder (why this works)

1. **0–3s:** card → WASD → moving. Done.
2. **3s–3min:** "PERFECT!" chimes and gold harvest numbers feel *slightly* better than expected; the player assumes luck.
3. **3–15min:** the combo badge fades in at B once. The player notices a letter in the corner they've never seen. They experiment. The 6s window and distinct-verb rule (loop2 §1.2) make spam fail and variety win — the *system teaches itself*.
4. **15min+:** a relic drop, a discovery toast, the Almanac tab, the feet-ring at S, the SSS broadcast with a bounty doubling. Every layer was visible from minute one; none was *explained*. The 3-second onboarding and the 50-hour mastery share one screen because the depth was never hidden *behind* UI — only behind *verbs*.

Onboarding invariant: **no tutorial ever re-appears** — `INTRO_SEEN_KEY` logic stays, and the environmental cues are rate-capped so a returning veteran's screen isn't re-lit with chimes they've outgrown.

---

## 4. Implementation Checklist (handoff notes, no scope creep)

- [ ] `index.html`: add `#combo-badge`, `#relic-slot`, `#discovery-toast` (hidden by default) after `#minimap-container`.
- [ ] `style.css`: 3 blocks (~60 lines) + `.hotkey-badge` reuse in `#relic-slot`; zero changes to any of the 9 protected elements' geometry.
- [ ] `hud.js`: `CAUSE_VERB` wit map after `escapeHtml`; combo badge + toast lifecycle methods on the HUD class; `Q` in the input binder (`main.js _keyDown` — tap vs hold 2.0s with the radial sweep).
- [ ] `particles.js`: add directional `punch` to `shakeOffset()` (additive, 12px clamp) — existing API unchanged.
- [ ] New `client/js/juice.js` (~120 lines): `JuiceDirector` (freeze-frames budget, punch routing, duck envelope, reduced-juice toggle). `node --check` all touched modules (Hard Gate 4).
- [ ] `renderer.js`: hit-stop `dt` freeze plumbing + center-exemption clip + chromatic triple-draw helper.
- [ ] `scripts/playtest-harness.mjs`: add the 3 new IDs to the HUD overlap audit list (§1.5) — they must assert empty at 1280×720.
- [ ] Playtest gate re-run required before any commit (project invariant).

**Residual risks:** combo-rank byte and relic snapshot fields depend on Loop 2/3 server work landing first — all client pieces here degrade gracefully (badge/toast simply never fire) if wired before the sim emits the events; the `Q` guide-label truncation guard needs one manual `scrollWidth` check in the harness.
