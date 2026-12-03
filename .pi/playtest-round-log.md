# Green Tech 2 — Autonomous Full-Round Playtest Log

| Field | Value |
| --- | --- |
| Verdict | **✅ OK** |
| Duration | 120s (requested) / 121s (played) |
| Strategy | balanced |
| Ephemeral server | http://127.0.0.1:36917 |
| SQLite (removed) | /tmp/gt2-round-62936-1796264146859.db |
| Server log | /tmp/gt2-playtest-round/server.log |
| Browser console log | /tmp/gt2-playtest-round/browser-console.log |
| Report MD | /home/lhl/proj/rust/green-tech-2/.pi/playtest-round-log.md |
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
| End level | 9 |
| Max level | 9 |
| XP (end) | 3912 |
| Final class | Warden |
| Evolutions | #0 @ 26.4s |
| Wood / Biomass / Credits (end) | 751 / 557 / 11 |
| Deaths / Respawns | 1 / 1 |
| Tech pips (Grove/Law/Tech) | 3 / 3 / 2 |
| Owned trees / structures (end) | 1 / 5 |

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
| 1 | CedarCleo | 4468 |
| 2 | LeafLuna | 4458 |
| 3 | Sprout **(you)** | 3922 |
| 4 | RootRex | 3843 |
| 5 | WeedWanda | 3527 |

Self rank: **3**, self eco score: **3922**.

## Frame Pacing & Netcode

| Metric | Value |
| --- | --- |
| avg FPS | 60 |
| p95 frame | 16.8 ms |
| max frame | 16.8 ms |
| jank frames >33ms | 2 |
| Snapshot rate | 30 Hz |
| Input→ack p95 | 63.7 ms |

## Audio & Juice

| Metric | Value |
| --- | --- |
| Particles spawned | 18239 |
| Floating texts spawned | 784 |
| Screen shakes | 1332 |
| Audio cues fired | cryptid:5, almanac:4, chop:1267, upgrade:140, bounty:1, footstep:319, ability:63, plant:6, evolve:1, hurt:5 |

## Actions & Counters

| Counter | Value |
| --- | --- |
| Primary actions sent | 144 |
| Abilities used | 4 |
| Structures placed | 13 (saplings: 3) |
| Tech pips bought | 8 |
| Bounties placed | 1 |
| Emotes sent | 8 |
| Flee episodes | 0 |
| Build attempts | 13 |
| Kills observed (kill_feed) | 30 |

## Progression Curve

| t (s) | Level | XP | Wood | Biomass | Credits | HP |
| --- | --- | --- | --- | --- | --- | --- |
| 5 | 2 | 307 | 176 | 73 | 5 | 100 |
| 10 | 3 | 521 | 215 | 93 | 10 | 100 |
| 15 | 4 | 748 | 269 | 124 | 11 | 100 |
| 20 | 4 | 982 | 263 | 164 | 8 | 100 |
| 25 | 4 | 1080 | 287 | 177 | 9 | 100 |
| 30 | 5 | 1345 | 326 | 219 | 17 | 160 |
| 40 | 5 | 1607 | 343 | 235 | 38 | 160 |
| 45 | 6 | 1823 | 415 | 269 | 52 | 160 |
| 50 | 6 | 2128 | 506 | 320 | 66 | 160 |
| 55 | 7 | 2398 | 609 | 375 | 0 | 160 |
| 60 | 7 | 2717 | 693 | 415 | 14 | 160 |
| 65 | 7 | 2968 | 715 | 449 | 69 | 160 |
| 70 | 8 | 3206 | 791 | 482 | 63 | 160 |
| 75 | 8 | 3422 | 818 | 528 | 97 | 160 |
| 80 | 8 | 3610 | 874 | 568 | 14 | 160 |
| 85 | 9 | 3746 | 836 | 571 | 31 | 160 |
| 90 | 9 | 3746 | 836 | 571 | 47 | 160 |
| 95 | 9 | 3781 | 824 | 567 | 64 | 160 |
| 100 | 9 | 3781 | 824 | 567 | 81 | 160 |
| 105 | 9 | 3842 | 826 | 567 | 97 | 160 |
| 110 | 9 | 3842 | 826 | 567 | 114 | 160 |
| 115 | 9 | 3877 | 776 | 567 | 131 | 160 |
| 120 | 9 | 3912 | 751 | 557 | 8 | 160 |

## Chronological Event Timeline

| t (s) | Event |
| --- | --- |
| 0 | round brain installed: strategy=balanced, duration=120s |
| 0.1 | bounty placed via #leaderboard-list .btn-bounty |
| 0.1 | engaging RegularLumberjack @ 838px (hp 100%) |
| 1 | climate event: SmogHaze (carbon 0, temp 21.5°C) |
| 1.3 | buy tech pip: Grove #1 (cost 40 credits) |
| 3.5 | class ability used on RegularLumberjack @ 257px |
| 3.9 | buy tech pip: Grove #2 (cost 80 credits) |
| 3.9 | harvesting nearest Tree @ 145px |
| 5 | climate event: Cool (carbon 0, temp 20.4°C) |
| 7.8 | placed Sapling at tile 109,67 (wood 190) |
| 13.8 | emote sent (KeyC) |
| 15.4 | buy tech pip: Law #1 (cost 40 credits) |
| 16.9 | placed PoliceStation at tile 107,87 (wood 279) |
| 26 | placed SolarPanel at tile 92,92 (wood 297) |
| 26.4 | evolution chosen: card index 0 (strategy=balanced) |
| 26.5 | harvesting nearest Tree @ 379px |
| 28.9 | emote sent (KeyC) |
| 29 | climate event: GaiaBloom (carbon 0, temp 16.4°C) |
| 34 | player died (level 5, hp=0); waiting for respawn |
| 37.7 | player respawned |
| 37.7 | placed Turret at tile 170,74 (wood 381) |
| 37.7 | engaging RegularLumberjack @ 979px (hp 100%) |
| 40.7 | buy tech pip: Tech #1 (cost 40 credits) |
| 41.1 | class ability used on RegularLumberjack @ 248px |
| 43.4 | harvesting nearest Tree @ 267px |
| 44 | emote sent (KeyC) |
| 46.7 | placed Wall at tile 166,56 (wood 431) |
| 54.7 | engaging RegularLumberjack @ 1298px (hp 100%) |
| 54.8 | buy tech pip: Law #2 (cost 80 credits) |
| 55.8 | placed Sapling at tile 161,40 (wood 609) |
| 59.1 | emote sent (KeyC) |
| 60.4 | class ability used on RegularLumberjack @ 259px |
| 64.9 | placed PoliceStation at tile 138,36 (wood 765) |
| 67.5 | buy tech pip: Tech #2 (cost 80 credits) |
| 71 | harvesting nearest Tree @ 223px |
| 71.5 | engaging RegularLumberjack @ 1355px (hp 100%) |
| 73.9 | placed SolarPanel at tile 120,32 (wood 843) |
| 74.1 | emote sent (KeyC) |
| 78.6 | class ability used on RegularLumberjack @ 257px |
| 79.4 | buy tech pip: Grove #3 (cost 140 credits) |
| 79.4 | harvesting nearest Tree @ 227px |
| 83 | placed Turret at tile 115,35 (wood 906) |
| 89.2 | emote sent (KeyC) |
| 92.1 | placed Wall at tile 116,37 (wood 836) |
| 101.2 | placed Sapling at tile 116,33 (wood 824) |
| 104.2 | emote sent (KeyC) |
| 110.3 | placed PoliceStation at tile 116,38 (wood 826) |
| 117.7 | buy tech pip: Law #3 (cost 140 credits) |
| 119.3 | emote sent (KeyC) |
| 119.4 | placed SolarPanel at tile 116,32 (wood 776) |

## Raw Logs

- Server (all stdout/stderr, timestamped): `/tmp/gt2-playtest-round/server.log`
- Browser (all console/pageerror/failed responses, timestamped): `/tmp/gt2-playtest-round/browser-console.log`
- JSON report: `/home/lhl/proj/rust/green-tech-2/.pi/playtest-round-report.json` and `/tmp/gt2-playtest-round/round-report.json`
