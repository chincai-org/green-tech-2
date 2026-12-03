# Green Tech 2 — Autonomous Full-Round Playtest Log

| Field | Value |
| --- | --- |
| Verdict | **✅ OK** |
| Duration | 120s (requested) / 121s (played) |
| Strategy | balanced |
| Ephemeral server | http://127.0.0.1:39477 |
| SQLite (removed) | /tmp/gt2-round-25452-1796258768998.db |
| Server log | /tmp/gt2-playtest-round/server.log |
| Browser console log | /tmp/gt2-playtest-round/browser-console.log |
| Report MD | /home/lhl/proj/rust/green-tech-2-second/.pi/playtest-round-log.md |
| Screenshots | 6 |
| Issues | 0 |

## Screenshots

- `01-spawn.png` — Spawn — initial HUD, bars, hotbar
- `02-early-base.png` — Early base — first placements & harvesting
- `evolution.png` — Evolution moment
- `03-mid-round.png` — Mid round — progression, climate, leaderboard
- `04-combat-or-boss.png` — Combat / boss window
- `05-late-round.png` — Late round — final state

## Verdict & Issues

**PASS** — all round gates satisfied (no panics, no page errors, progression made, avgFps ≥ 30).

## Progression

| Metric | Value |
| --- | --- |
| Start level | 1 |
| End level | 7 |
| Max level | 7 |
| XP (end) | 2400 |
| Final class | Warden |
| Evolutions | #0 @ 26.8s |
| Wood / Biomass / Credits (end) | 228 / 200 / 49 |
| Deaths / Respawns | 1 / 1 |
| Tech pips (Grove/Law/Tech) | 3 / 2 / 2 |
| Owned trees / structures (end) | 1 / 8 |

## Climate

| Metric | Value |
| --- | --- |
| Carbon start → end | 0 → 0 |
| Temperature start → end | 21.8 → 14.1 °C |
| Active event transitions | 2 |
| Events seen | SmogHaze, Cool, GaiaBloom |

## Leaderboard (end of round)

| # | Player | Eco Score |
| --- | --- | --- |
| 1 | CedarCleo | 4361 |
| 2 | PalmPia | 4229 |
| 3 | WeedWanda | 3922 |
| 4 | LeafLuna | 3826 |
| 5 | CloverCal | 3531 |

Self rank: **7**, self eco score: **2549**.

## Frame Pacing & Netcode

| Metric | Value |
| --- | --- |
| avg FPS | 60 |
| p95 frame | 16.8 ms |
| max frame | 16.8 ms |
| jank frames >33ms | 2 |
| Snapshot rate | 30 Hz |
| Input→ack p95 | 62.6 ms |

## Audio & Juice

| Metric | Value |
| --- | --- |
| Particles spawned | 14019 |
| Floating texts spawned | 965 |
| Screen shakes | 1008 |
| Audio cues fired | upgrade:124, chop:1108, bounty:1, footstep:319, ability:47, plant:6, hurt:4, evolve:1 |

## Actions & Counters

| Counter | Value |
| --- | --- |
| Primary actions sent | 142 |
| Abilities used | 2 |
| Structures placed | 13 (saplings: 3) |
| Tech pips bought | 7 |
| Bounties placed | 1 |
| Emotes sent | 8 |
| Flee episodes | 0 |
| Build attempts | 13 |
| Kills observed (kill_feed) | 21 |

## Progression Curve

| t (s) | Level | XP | Wood | Biomass | Credits | HP |
| --- | --- | --- | --- | --- | --- | --- |
| 5 | 2 | 366 | 190 | 71 | 4 | 100 |
| 10 | 3 | 728 | 254 | 107 | 4 | 100 |
| 20 | 4 | 950 | 244 | 146 | 4 | 100 |
| 25 | 4 | 1168 | 302 | 174 | 24 | 100 |
| 30 | 5 | 1495 | 374 | 213 | 10 | 160 |
| 35 | 5 | 1673 | 426 | 239 | 2 | 160 |
| 40 | 6 | 1816 | 392 | 226 | 35 | 160 |
| 45 | 6 | 1946 | 432 | 242 | 8 | 160 |
| 50 | 6 | 1981 | 420 | 238 | 20 | 160 |
| 55 | 6 | 2042 | 422 | 238 | 33 | 160 |
| 60 | 6 | 2042 | 422 | 238 | 45 | 160 |
| 65 | 6 | 2077 | 372 | 238 | 58 | 160 |
| 70 | 6 | 2142 | 392 | 246 | 11 | 160 |
| 75 | 6 | 2177 | 367 | 236 | 25 | 160 |
| 80 | 6 | 2177 | 367 | 236 | 40 | 160 |
| 85 | 6 | 2212 | 297 | 206 | 55 | 160 |
| 90 | 6 | 2212 | 297 | 206 | 70 | 160 |
| 95 | 6 | 2247 | 285 | 202 | 85 | 160 |
| 100 | 6 | 2265 | 283 | 202 | 100 | 160 |
| 105 | 6 | 2265 | 283 | 202 | 116 | 160 |
| 110 | 6 | 2300 | 233 | 202 | 132 | 160 |
| 115 | 6 | 2300 | 233 | 202 | 8 | 160 |
| 120 | 7 | 2400 | 228 | 200 | 46 | 160 |

## Chronological Event Timeline

| t (s) | Event |
| --- | --- |
| 0 | round brain installed: strategy=balanced, duration=120s |
| 0.1 | bounty placed via #leaderboard-list .btn-bounty |
| 0.1 | engaging RegularLumberjack @ 461px (hp 100%) |
| 1 | climate event: SmogHaze (carbon 0, temp 21.5°C) |
| 1.3 | buy tech pip: Grove #1 (cost 40 credits) |
| 1.8 | harvesting nearest Tree @ 306px |
| 3.8 | buy tech pip: Grove #2 (cost 80 credits) |
| 5 | climate event: Cool (carbon 0, temp 20.4°C) |
| 7.8 | placed Sapling at tile 186,39 (wood 223) |
| 13.8 | emote sent (KeyC) |
| 13.9 | player died (level 4, hp=0); waiting for respawn |
| 17.8 | player respawned |
| 17.8 | placed PoliceStation at tile 155,59 (wood 274) |
| 17.8 | harvesting nearest Tree @ 320px |
| 20.2 | engaging RegularLumberjack @ 666px (hp 100%) |
| 22.7 | class ability used on RegularLumberjack @ 245px |
| 23 | harvesting nearest Tree @ 166px |
| 23.2 | engaging RegularLumberjack @ 859px (hp 100%) |
| 26.8 | evolution chosen: card index 0 (strategy=balanced) |
| 26.9 | placed SolarPanel at tile 155,77 (wood 312) |
| 26.9 | engaging RegularLumberjack @ 188px (hp 100%) |
| 27.3 | buy tech pip: Law #1 (cost 40 credits) |
| 27.3 | harvesting nearest Tree @ 223px |
| 27.8 | engaging RegularLumberjack @ 1321px (hp 100%) |
| 28.9 | emote sent (KeyC) |
| 29 | climate event: GaiaBloom (carbon 0, temp 16.4°C) |
| 34 | class ability used on RegularLumberjack @ 246px |
| 34.3 | buy tech pip: Tech #1 (cost 40 credits) |
| 35.4 | harvesting nearest Tree @ 138px |
| 35.9 | placed Turret at tile 175,92 (wood 446) |
| 42 | engaging RegularLumberjack @ 711px (hp 100%) |
| 44 | emote sent (KeyC) |
| 44.9 | buy tech pip: Law #2 (cost 80 credits) |
| 44.9 | harvesting nearest Tree @ 286px |
| 45 | placed Wall at tile 176,93 (wood 432) |
| 54.1 | placed Sapling at tile 176,89 (wood 420) |
| 59.1 | emote sent (KeyC) |
| 63.1 | placed PoliceStation at tile 177,93 (wood 422) |
| 66.2 | buy tech pip: Tech #2 (cost 80 credits) |
| 72.2 | placed SolarPanel at tile 177,89 (wood 392) |
| 74.2 | emote sent (KeyC) |
| 81.2 | placed Turret at tile 177,94 (wood 367) |
| 89.3 | emote sent (KeyC) |
| 90.2 | placed Wall at tile 177,88 (wood 297) |
| 99.3 | placed Sapling at tile 177,95 (wood 285) |
| 104.4 | emote sent (KeyC) |
| 108.4 | placed PoliceStation at tile 173,93 (wood 283) |
| 112.4 | buy tech pip: Grove #3 (cost 140 credits) |
| 117.4 | placed SolarPanel at tile 173,89 (wood 233) |
| 119.5 | emote sent (KeyC) |

## Raw Logs

- Server (all stdout/stderr, timestamped): `/tmp/gt2-playtest-round/server.log`
- Browser (all console/pageerror/failed responses, timestamped): `/tmp/gt2-playtest-round/browser-console.log`
- JSON report: `/home/lhl/proj/rust/green-tech-2-second/.pi/playtest-round-report.json` and `/tmp/gt2-playtest-round/round-report.json`
