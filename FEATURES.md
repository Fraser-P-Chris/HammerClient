# FEATURES.md — what to build, and what we don't know yet

Every feature the client needs, with priorities, and (§Open questions)
every question that is still open. Tick a feature (`- [x]`) when the
user confirms it is done, and record it in MODLOG.

References: `CLIENT` = CLIENT.md (decisions, architecture, drawing),
`RULES` = RULES.md (how each rule works), `DATA` = DATA.md. "DATA
rules/…" names the converted file(s) in `../data` a feature reads;
"(not converted)" = conversion still to do first.

Detailed specifications for each feature were drafted on 2026-12-12 in
`../clientfeaturespecs` as suggestions (not approved). Their main points
are folded in here and in CLIENT §3.

**Priority tags**
- [P1] Needed for a first playable slice: campaign map 1, one fight,
  start to victory or defeat.
- [P2] Needed for the full single-player campaign.
- [P3] Extras: random scenarios, polish, nice-to-haves.
- [LATER] Postponed by a user decision (multiplayer, CLIENT §1).

**Suggested order for the first slice:** load rules, map and tileset;
draw the map with scrolling, zoom and cut levels; draw units; select and
move a unit; shoot with the decoded hit chance; end turn; a basic enemy;
win or lose (CLIENT §5).

## A  FOUNDATION

- [ ] **A1** [P1] Load all rule files at start-up (weapons, powers, vehicles, squad weapons, core rules, random characters, experience, armoury, AI weights, names, sounds, animations ...). DATA rules/*.txt
- [ ] **A2** [P1] Load a map: terrain (7 levels), objects, units, squads, items/canisters, triggers, reactors, objectives, vehicles, sounds, animated objects, mission text. DATA maps/NN/*
- [ ] **A3** [P1] Load the map's tileset art and tile types (move cost, cover, sight/move blocking, strength, damaged/destroyed frames). DATA tilesets/*, tiles/tile_types.txt
- [ ] **A4** [P1] Game state model: sides, squads, units, vehicles, items, map cells, turn counter, mission state. Kept separate from drawing so rules can be tested headless. Suggested: commands in, events out (CLIENT §3).
- [ ] **A5** [P1] Random number source that can be seeded (repeatable tests, replays of a bug). Suggested: separate gameplay, campaign and cosmetic streams (CLIENT §3).
- [ ] **A6** [P1] Game loop with states: menu, bridge/setup, combat, debrief, cutscene.
- [ ] **A7** [P1] Scripted test hooks: drive the game and read its state and UI from tests (CLIENT §3: headless rule tests + scripted window).
- [ ] **A8** [P2] Settings file (options, volumes, resolution, key bindings).
- [ ] **A9** [P2] Key bindings from the user's own list (keymap.dta is not used). Given so far: level keys (CLIENT §3, "Keys given so far"); the rest not yet.

## B  MAP DRAWING AND CAMERA

- [x] **B1** [P1] Isometric drawing of tiles and objects, 7 height levels, in the right draw order. DATA tilesets, tiles/occlusion.txt
- [ ] **B2** [P1] Units, vehicles, items and effects drawn in the same order (redraw neighbours over units as the occlusion list says). Characters standing, in order after their square's object: done. Redraw step, vehicles, items, effects: not yet.
- [ ] **B3** [P1] Scroll the map (mouse at edge, keys, drag). Edge and drag done; keys wait for A9.
- [x] **B4** [P1] Smooth zoom with the mouse wheel, 200 % to 25 % (user, CLIENT §1; the original had 100 / 50 / 25 % steps).
- [ ] **B5** [P1] Cut levels: show up to level N (1-7), up/down one level, auto-cut to the selected unit's level. Needed to see inside buildings and underground. Up/down and jump to a level with keys done; auto-cut waits for units.
- [ ] **B6** [P2] Building blackout: hide building interiors until seen/entered.
- [ ] **B7** [P2] Animated map objects (machines, fires, ...) with their timing. DATA rules/animated_objects.txt
- [ ] **B8** [P2] Palette colour cycles (flowing lava, lights). DATA rules/colour_cycles.txt
- [ ] **B9** [P2] Grid overlay toggle.
- [ ] **B10** [P2] Mini-map / tactical map with unit dots, zoom x1/x2, click to jump. DATA rules/minimap_colours.txt
- [ ] **B11** [P2] Damaged and destroyed versions of walls and objects swap in when hit (B and M work together).
- [ ] **B12** [P3] Colour filters. DATA (not converted: Filters\wh40k.flt)
- [ ] **B13** [P2] Shadows under units (shared art "man_shadow").

## C  UNITS ON SCREEN

- [ ] **C1** [P1] Unit animation by action, facing (8 directions) and weapon(s) held: stand, walk, run, crouch, turn, fire, throw, hit, die ... DATA animation/*, rules/animations.txt
- [ ] **C2** [P1] Weapon drawn in the right spot on each frame. DATA rules/weapon_positions.txt
- [ ] **C3** [P2] Weapon-specific deaths (melta, plasma, lascannon, multi-melta get their own). RULES §6
- [ ] **C4** [P1] Unit markers: selection, squad colour/symbol, overwatch eye, in-vehicle, broken/burning icon.
- [ ] **C5** [P2] Animation speed settings (characters and effects separately), animations on/off.
- [ ] **C6** [P1] Projectiles and effects: bolts, plasma, flame, lascannon beam, missiles, grenades, explosions, smoke, radiation, stasis, vortex, psychic effects, jump-pack flight.
- [ ] **C7** [P2] Bodies and item piles left on the map (canisters). DATA shared/can

## D  TURNS AND ACTION POINTS  (RULES §3)

- [ ] **D1** [P1] Side-by-side turns; End Turn.
- [ ] **D2** [P1] AP per unit, refilled each turn; every action spends AP from rules/game.txt [action_points]. Read the values, never hard-code them. half_turn = 4 there, meaning unknown.
- [ ] **D3** [P1] AP loss when burning (12) or broken (18) at turn start.
- [ ] **D4** [P1] Overwatch: keep AP, fire at enemies that come into view during the enemy turn; Initiative order; minimum chance 35; cancelled by moving.
- [ ] **D5** [P2] Turn counter (for turn triggers and turn limits).
- [ ] **D6** [P1] Enemy turn runs the AI (section O) with the camera following.

## E  MOVEMENT  (RULES §2)

- [ ] **E1** [P1] Pathfinding on the 3D grid with per-tile move costs, slopes, walls between cells, doors, levels.
- [ ] **E2** [P1] Walk (3 AP/cell) and run (2 AP/cell, sets "ran this turn").
- [ ] **E3** [P1] Turning (1 AP per facing step); right-click to face a point.
- [ ] **E4** [P1] Crouch / stand (2 AP each). Terminators can't run or crouch.
- [ ] **E5** [P1] Open doors (2 AP); locked doors need a key or trigger.
- [ ] **E6** [P1] Show path before moving (option: click once to preview, twice to go).
- [ ] **E7** [P2] Point saving option: stop with enough AP for one shot.
- [ ] **E8** [P2] Group moves: rally (all to one point) and formation (keep shape).
- [ ] **E9** [P2] Jump packs: 10 AP per jump, max 24 cells, 120 fuel per mission, 1 fuel per cell, needs line of sight, several jumps per turn.
- [ ] **E10** [P2] Multi-select: click, Ctrl+click, drag a box.
- [ ] **E11** [P2] Stop moving when an enemy comes into view (needed for overwatch and reaction fire to make sense). (open list)

## F  SIGHT AND DETECTION

- [ ] **F1** [P1] Line of sight per unit through the 3D grid (walls, objects, floors, slopes, smoke). Exact algorithm still to decode; a stand-in is in the open list.
- [ ] **F2** [P1] Fog of war: only enemies some friendly unit can see are shown.
- [ ] **F3** [P1] "Next enemy" and the list of visible enemies for the selected unit, with count.
- [ ] **F4** [P2] Blind smoke blocks sight.
- [ ] **F5** [P2] Scanner item: range 30, shows all life, vehicles, smoke and radiation as coloured dots. RULES §14
- [ ] **F6** [P2] Terror/fear sight checks feed morale (section I).

## G  RANGED COMBAT  (RULES §5)

- [ ] **G1** [P1] Hit chance formula: BS + weapon bonuses + range band bonus, point blank +50, crouched target -10, ran -30, aimed +10 at double AP. RULES §5.1
- [ ] **G2** [P1] Target cursor info: hit chance (x visibility estimate), wound estimate, AP cost, distance; warnings for blocked, no sight, out of range.
- [ ] **G3** [P1] Real bullet path through the fine 3x3x3 grid: penetration budget, cover objects, characters (30), vehicles (100); every thing on the path takes the hit. RULES §5.3
- [ ] **G4** [P1] Misses scatter and fly on; can hit others.
- [ ] **G5** [P1] Ammo clips: rounds per clip, reload from inventory (keep partial clips).
- [ ] **G6** [P2] Weapon jams (about 1 in 200), clear jam 15 AP.
- [ ] **G7** [P2] Sustained fire: follow-up shots at reduced AP, same accuracy, no turning.
- [ ] **G8** [P2] Multi-shot weapons (storm bolter 2, assault cannon 20 per volley).
- [ ] **G9** [P2] Weapon modes: Heavy Plasma Gun max/low power (max needs a turn to recharge), combi-weapons' two modes, missile types.
- [ ] **G10** [P2] Throwing: range = Strength / 4; thrown grenade explodes at once; thrown item doesn't.
- [ ] **G11** [P2] Blast radius weapons and grenades.
- [ ] **G12** [P2] Passengers fire from a Rhino's sides and rear.

## H  DAMAGE AND HEALTH  (RULES §6)

- [ ] **H1** [P1] Hit on a character: Toughness vs Strength roll, armour roll, armour wear, character damage dice, death. RULES §6
- [ ] **H2** [P1] Dice lists (flat bonus + up to 11 dice) for armour damage, character damage, penetration.
- [ ] **H3** [P2] Storm shield blocks half of hits.
- [ ] **H4** [P2] Daemons: no armour wear (except Bloodthirster).
- [ ] **H5** [P2] Healing: medi-pack 25-45 (self only), Apothecary heal (adjacent, facing, AP shown).
- [ ] **H6** [P2] Pink Horror splits into two Blue Horrors when killed.
- [ ] **H7** [P1] Death: remove unit, drop its items as a body canister, squad update, morale tests.

## I  HAND-TO-HAND, MORALE, FIRE  (RULES §7, §9, §10)

- [ ] **I1** [P1] Melee: WS roll per strike, Initiative order, attacker's full Attacks then defender's reply (even at 0 AP), 10 AP per round.
- [ ] **I2** [P2] Two-weapon +1 attack, weapon stat modifiers (I, A, AP).
- [ ] **I3** [P2] Gang-up attacks: 2nd attacker +1, 3rd +2; up to 32 attackers.
- [ ] **I4** [P2] Bloodthirster whip reach 3.
- [ ] **I5** [P2] Break tests: causes (squad death, melee attack, terror), 2d60 vs best Leadership within 5 cells, shaken -> broken, rally each turn, daemons immune, cultists break at once. RULES §10
- [ ] **I6** [P2] Broken units can't be selected or ordered.
- [ ] **I7** [P2] Fire: catch fire chance, burning damage, fire goes out, burning units out of control, Flamer daemons immune. RULES §9

## J  PSYCHIC POWERS  (RULES §11)

- [ ] **J1** [P2] Force points: random 1-6 per turn per psyker.
- [ ] **J2** [P2] Cast: 20 AP + force points; success chance by psyker level vs power level; targeting with range and sight checks.
- [ ] **J3** [P2] Lasting powers: drain force points each turn; Nullify button; end when the psyker dies. Durations from rules/powers.txt.
- [ ] **J4** [P2] Each of the 25 powers' own effect (damage, area, teleport/gate/displacement, buffs like Quickening and Iron Arm, Machine Curse, Scan, Smite, Vortex, Storm of Wrath, Destroy Daemon roll, Purge Psyker, shields and auras, Chaos sorcery). DATA rules/powers.txt
- [ ] **J5** [P2] Learn one power per Librarian level (selection screen).

## K  VEHICLES  (RULES §12)

- [ ] **K1** [P2] Vehicle units: AP (60, Land Speeder 90), facing, movement limits (level ground, no narrow gaps).
- [ ] **K2** [P2] Hit side and location, penetration vs side armour, damage charts (slowed, immobilised, guns damaged/destroyed, destroyed). RULES §12
- [ ] **K3** [P2] Vehicle weapons with unlimited ammo; Dreadnought shared sustained fire.
- [ ] **K4** [P2] Rhino transport: board/leave from the 3 rear cells (10 AP), capacity 10 (or 5 Terminators), pre-loading before a mission, passengers fire out.
- [ ] **K5** [P2] Wrecks.
- [ ] **K6** [P2] Vehicles lost in the campaign stay lost.

## L  ITEMS AND INVENTORY  (RULES §14)

- [ ] **L1** [P1] One ranged + one melee weapon, loaded clip, 12 item slots. Terminators carry no items. Never drop the only weapons.
- [ ] **L2** [P1] Pick up / drop (4 AP), from loose items, piles, crates, bodies.
- [ ] **L3** [P2] Inventory screen in combat: reload, unjam, throw, prime grenade, place melta bomb, use scanner/medi-pack/key.
- [ ] **L4** [P2] Melta bomb timer in half turns.
- [ ] **L5** [P2] Keys and locked doors.
- [ ] **L6** [P2] Special grenades: blind, rad (lasting field), vortex, stasis, haywire, anti-plant.
- [ ] **L7** [P2] Found items go to the armoury after the mission.

## M  DESTRUCTIBLE TERRAIN

- [ ] **M1** [P2] Walls and objects have strength 0-63; penetration beats it = destroyed (may chain), lower = damaged. RULES §8.3
- [ ] **M2** [P2] Which weapons destroy plants, trees, metal, stone; frames shown. DATA rules/destroy.txt
- [ ] **M3** [P2] Anti-plant weapons clear vegetation.

## N  MISSION SCRIPTING  (RULES §17)

- [ ] **N1** [P1] Victory/defeat: objectives done / all player units dead.
- [ ] **N2** [P1] Objectives on cells, characters, objects, items: get to, kill, destroy, manipulate, pick up; radius, AP needed, who must do it, XP, alt-destroy; results: instant win/lose, one of many, text/sound.
- [ ] **N3** [P2] Triggers: button, proximity (radius, sight, single use), turn, character (proximity, death, first hit), minimum enemies, key.
- [ ] **N4** [P2] Reactors: door lock, reinforcements (squad type, level, AI, pool), information (text, sound, speech), trap (direction, weapon, starts on). RULES §17.1
- [ ] **N5** [P2] Links: many-to-one and one-to-many; "activate" and "enable".
- [ ] **N6** [P2] Mission ending settings: turn limit, secure area.
- [ ] **N7** [P2] Per-character difficulty: level at easy/normal/hard and chance to appear; alternate start locations picked at random.
- [ ] **N8** [P2] Techmarine manipulate action on objects (control panels).
- [ ] **N9** [P2] Mission objectives screen; in-game messages from the mission text (reactor messages). DATA maps/NN/mission.txt
- [ ] **N10** [P2] Stay on the map after winning to collect items, then end.

## O  ENEMY AI  (RULES §19)

- [ ] **O1** [P1] Basic AI: move toward and shoot visible player units.
- [ ] **O2** [P2] AI roles: sniper, standing/patrolling guard, spotter, scout, assault, reserve, flesh hound. DATA rules/random_ai.txt
- [ ] **O3** [P2] Action rankings per unit type (shoot, melee, grenade, aimed shot, cover, overwatch, cast, jump). DATA rules/ai_weights.txt
- [ ] **O4** [P2] Target priorities and power weights. DATA rules/game.txt
- [ ] **O5** [P2] Difficulty changes enemy skill and smarts.
- [ ] **O6** [P2] AI plays its turn through the same rules as the player (no cheating paths), so tests cover both.
Note: the AI code is not decoded yet; O2-O5 need research first.

## P  CAMPAIGN AND BETWEEN MISSIONS  (RULES §16)

- [ ] **P1** [P2] Company roster that persists: 8 squads of 5 + 10 special characters, names, stats, XP, kills, missions, honours, powers. Dead stay dead. DATA rules/names.txt, rules/random_characters.txt
- [ ] **P2** [P2] Mission order of the 15 campaign maps. DATA rules/game.txt
- [ ] **P3** [P2] Cathedral bridge hub: briefing, squad selection, equipping, vehicle setup, options/save, enter combat.
- [ ] **P4** [P2] Briefing from Captain Kruger (text, speech). DATA text/briefings.txt
- [ ] **P5** [P2] Squad selection: up to 3 squads, one of each special character; unlocks set per mission; swap marines between squads (Terminators need the Crux Terminatus).
- [ ] **P6** [P2] Squad equipping under squad rules, from the armoury stock; greyed-out items that break the rules. DATA rules/squad_weapons.txt, rules/armoury.txt
- [ ] **P7** [P2] Armoury stock rolled per difficulty; grows with found items.
- [ ] **P8** [P2] Vehicle setup (assigned vehicles; Rhino loading).
- [ ] **P9** [P2] Psyker power selection for Librarians.
- [ ] **P10** [P2] Targets of opportunity: optional side missions picked on a planet screen; the main mission skips the rest.
- [ ] **P11** [P2] Debriefing: XP earned, honours, accuracy, kills, promotions.
- [ ] **P12** [P2] Experience, ranks (500/1800/3500), one promotion per mission, stat re-roll on promotion, Hero/Mighty Hero +1 Attack each, no stat growth in Terminator armour. DATA rules/experience.txt
- [ ] **P13** [P2] Honours: Crux Terminatus, Marksman, Imperial Laurel, Purity Seal.
- [ ] **P14** [P2] Rename marines.
- [ ] **P15** [P3] Ending sequence after the last mission.

## Q  GAME MODES AND DIFFICULTY

- [ ] **Q1** [P2] New campaign with difficulty choice (4 levels).
- [ ] **Q2** [P2] Single scenario: finished campaign missions and custom maps from the editor; player side Ultramarines.
- [ ] **Q3** [P3] Random scenario generator: map size, hills, object densities, terrain type (7), mission type (5), enemy level 1-10, player force settings, vehicle-friendly terrain, random weapons. DATA (not converted: RandomMaps\*.smf, Sets\GEN_*.set, PlanetDesc/RandomPlanets/RandSMFtext/BugHunt.dat)
- [ ] **Q4** [P2] Difficulty effects: reinforcement chance, enemy levels and appearance chance, AI smarts, armoury stock.
- [ ] **Q5** [P3] Mighty Hero mode: single save slot, overwritten automatically.

## R  SAVE AND LOAD

- [ ] **R1** [P2] Our own save format (readable text where possible): full combat state mid-mission and campaign state between missions.
- [ ] **R2** [P2] Autosave at the start of the player's turn.
- [ ] **R3** [P2] Save/load screens drawn in our UI (no OS file picker).
- [ ] **R4** [P3] Mighty Hero single-slot autosave (on death, turn end, quit).

## S  SOUND

All sound is converted to 16-bit WAV in `sounds/`, with `sounds/sounds.txt` describing each file and `rules/sounds.txt` the game's sound table (DATA §8).
- [ ] **S1** [P1] Sound engine: play WAVs, several at once, master/music/effects volume.
- [ ] **S2** [P1] Weapon sounds: fire, impact, miss (melee miss sound too), explosions, reload, jam.
- [ ] **S3** [P2] Unit voices per action, separate sets for Ultramarines and Chaos (select, move, attack, hit, die, failed break test, rally ...). Option to switch combat voices off.
- [ ] **S4** [P2] Footsteps by tile type, with overall volume.
- [ ] **S5** [P1] Interface sounds (buttons, menus, errors).
- [ ] **S6** [P2] Music per context: menu/interface, single scenario, random scenario, victory, defeat, one track per campaign mission; end-of-mission sounds. Music on/off.
- [ ] **S7** [P2] Ambient map sound from the map's sound markers: one global loop, global override (indoors, only when visible), local sounds (radius, volume, optional falloff), random sounds (min/max interval). DATA maps/NN/sounds.txt
- [ ] **S8** [P2] Sounds from scripted events: information reactors, objective messages, briefing speech.
- [ ] **S9** [P2] Effect sounds: fire catching (burning), psychic powers, jump pack, vehicles moving, doors, traps.
- [ ] **S10** [P3] Positional sound (pan/volume by distance from the camera).

## T  VIDEO

- [ ] **T1** [P2] Play cutscenes (13 converted to WebM, VP9 + Opus). DATA video/*.webm, video/video.txt
- [ ] **T2** [P2] Opening video before the main menu, skippable by click/key.
- [ ] **T3** [P2] Videos between campaign missions; option to switch them off.
- [ ] **T4** [P3] Ending video.

## U  USER INTERFACE  (new design; the old UI checklist at the end of this section is reference only)

- [ ] **U1** [P1] All screens and dialogs drawn in our own UI, reachable by scripted tests (CLIENT §1). Confirm boxes (quit, overwrite save) are our own too.
- [ ] **U2** [P1] Combat HUD: selected unit name, AP, health, armour (numbers and bars), all stats on demand, weapons, rounds in clip, squad buttons, next unit, next enemy, end turn.
- [ ] **U3** [P1] Action buttons: overwatch, crouch/stand, move mode, aim, board/leave vehicle, jump, heal, manipulate, cast/nullify power, inventory, map, objectives, options, encyclopedia.
- [ ] **U4** [P1] Cursors for move, fire, throw, jump, power (valid/invalid). DATA cursors/*
- [ ] **U5** [P1] Hover help text with the bound key.
- [ ] **U6** [P1] Main menu: new game, load, options, quit (multiplayer later).
- [ ] **U7** [P2] Options: show paths, point saving, grid, auto-cut, movies, animations, animation speeds, music, voices, volumes, resolution/window, key bindings.
- [ ] **U8** [P2] Encyclopedia: characters, weapons, vehicles, powers, with pictures. DATA text/encyclopedia.txt
- [ ] **U9** [P2] Bridge, squad, equipping, vehicle, power selection, debrief screens (section P).
- [ ] **U10** [P2] Message log / pop-ups for game events (hits, jams, vehicle damage results, objective done, reinforcements).
- [ ] **U11** [P2] Fonts. DATA fonts/*  (font descriptions still copied as text, not yet our own format)
- [ ] **U12** [P2] Menu art. DATA menus/*  (layouts not yet our own format; may be replaced by the new UI)
- [ ] **U13** [P3] Credits screen. DATA text/credits.txt
- [ ] **U14** [P3] Title pictures. DATA pictures/*


**Old UI checklist** (reference only, from the manual; what the player
needs to see and do, not a layout):
- Selection: click one unit, Ctrl+click several, drag a box. Left-click
  moves or fires; right-click turns to face a point. Hover shows help
  and the hotkey.
- Combat screen for the selected unit: name, AP, armour, health (number
  and bar), "more info" with all stats, squad buttons, next unit, next
  visible enemy (with count), visible-enemy buttons, ranged and melee
  weapon icons, rounds in clip.
- Buttons: overwatch, rally/formation, board/disembark, end turn, jump
  pack (with fuel), apothecary heal, techmarine manipulate (with AP
  cost), invoke power (with force points), nullify, options, map (zoom
  x1/x2), objectives, inventory, encyclopedia.
- View: 100 / 50 / 25 % zoom; cut level up/down or to 1–7; auto-cut to
  the selected unit's level; grid; show paths (click once to show,
  twice to move).
- Options: show paths, point saving, grid, auto-cut, movies, animations,
  character and effect animation speed, music, voices, volumes,
  resolution, hotkeys.
- Main menu: new game (campaign / single / random), load, multiplayer,
  options, quit.
- Squad screens: choose squads and special characters (stats, portrait,
  name editing, powers, honours); configure squads (loaded clip + 12
  slots, armoury tabs weapons / equipment / grenades / powers, greyed
  items break squad rules); vehicles (pick where allowed, load Rhino).
- After a mission: victory/defeat, debriefing.

## V  TEXT

- [ ] **V1** [P1] Interface text by number. DATA text/interface.txt
- [ ] **V2** [P2] Briefings, mission messages, encyclopedia, credits, unit names.
- [ ] **V3** [P3] Room for other languages later (all text from files, none in code).

## W  POSTPONED

- [ ] **W1** [LATER] Multiplayer: hosting/joining, lobby, unit limits per player, start locations, last side standing wins, 4 powers per Librarian. RULES §20. Don't build now (CLIENT §1).

## Open questions

One list for the whole project. When a question is answered, write the
answer where it belongs (RULES, DATA, CLIENT) and delete it here. Each
names the features it blocks.

### For the user to decide

- **A9** The rest of the key binding list (level keys given; scrolling
  and every other action still open).
- **A4** Shots resolved at once (events drive the animation) or stepped
  over frames? (Suggested: at once.)
- **CLIENT §3** Adopt the suggested architecture?
- **E6** Hover path line always, or only after the first click?
- **E2** Move mode (walk/run) global or per unit?
- **A8** Settings file next to `../data` or in the user's settings folder?
- **A5** Replays (seed + command log) as a feature, or only for bug
  reports?
- **T2** Opening video on every start or only the first?
- **CLIENT §1** macOS builds too, or Windows only?
- **P2** Combat experience counts only ranged attacks in the original
  (walkthrough): copy the bug or fix it?
- Is the user's game patched to v1.2?

### Rules the code has not settled ([P1] first)

- **F1** Line of sight: the algorithm is not read. A stand-in: trace a
  straight line through each square's 27 small blocking cells, floors
  blocking lines between levels (our own, unverified). Still needed
  from the code: eye height, which grid row is north, how floors and
  slopes count, whether units block. Start from the fire action
  FUN_00444ea0 → FUN_00446fc0; the visibility check (RULES §5.2) and the
  bullet tracer (§5.3) are the best lead.
- **E1** How a tile's `move_cost` combines with walk 3 / run 2 per
  square (biggest movement unknown). Also blocked edges and diagonals,
  changing level on slopes, passing through friendly units, how slopes
  affect movement and sight.
- **E3, D2** What `half_turn` (4 AP) is.
- **D1** Does the player always move first?
- **D4** Overwatch: only enemies that newly come into view? Is 35 a
  threshold (no shot below) or a floor (raised to 35)? Which actions
  cancel it? Tie-break for equal Initiative?
- **E11** Does a move stop when a new enemy comes into view, and does
  overwatch fire per step?
- **E4, G1** Is the −10 to-hit flag really crouching? And which byte
  is the crouch state: file 0x19F or 0x19B (ORIGINAL §4.4)?
- **E5** How a tile is marked as a door and where its open picture is;
  do doors close again; is a key used up?
- **F2** Is visibility updated per step or at the end of a move?
- **G5** Where the reload AP comes from.
- **H1** In melee, does the attacker's Strength replace the weapon's?
  Armour dice 1d60 vs 2d60 for one or two protection values. Where the
  target's armour dice come from.
- **I1** Does Initiative change melee strike order? Can units one level
  apart fight? Which units FUN_00483980 makes pay the extra-attacker AP.
- **I5, I6** Broken units: do they really just stand still (no flee
  code found; does that match the user's memory)? Does the AI move its
  own broken units? Do broken units strike back or use reaction fire?
  Why lose 18 AP if they can't act anyway?
- **N1, N2** What objective result "counts as one goal met" means; is a
  turn limit a loss? Does an objective follow its unit or its square?
- **N3** Can enemy units set off triggers? Does a unit already inside a
  proximity radius at the start fire it? Does the game read a character
  trigger's unit number or the unit's `character_trigger`?
- **N4** Reactor type 6 (8 in the maps) is unnamed.
- **N6, D5** Is a "turn" a full round or one side's turn?
- **G11** Blast radius: the data value or the data value + 1 (as the
  manual shows)?
- **G1** The Chaos point-blank check (FUN_0048f090).
- **J2, J4** Psychic powers: the success table is not found in the
  code; does a failed cast still cost force points and AP? Manual and
  walkthrough disagree on Smite range (3 / 24), Fire Storm (2 FP L2 /
  3 FP L3), Quickening, Iron Arm; check `rules/powers.txt` and the code.
  Haywire against Chaos Terminators and Holocaust setting units alight:
  the walkthrough saw neither (bugs?).
- **L4** Melta bomb AP: no entry in `rules/game.txt` (manual 20).
- **O1–O5** How the original AI picks targets and moves (not read).
- **Q3** The random generator's enemy-per-level table is a guess.
- **T3** Which video plays between which missions.
- **K2** The vehicle hit routine for shots in flight (FUN_004a3dc0); a
  destroyed vehicle's standing frame.
- **Q2** The manual's "9 squads and 12 vehicles" limit: player only?

### Data and drawing

- **A2** Key names in DATA §7.3–7.12 that were not recorded before must
  be checked against `../data` (DATA §7, "Key names").
- **B2** What `tiles/occlusion.txt` is for: squares redrawn over a unit,
  or a random-map table (two readings of the code).
- **B6** Building blackout: which side each bit belongs to, and how the
  game draws it.
- **C1** What W and M mean for non-character animations; the third step
  number; groups 2, 4, 7.
- **B12** Colour filters: format not decoded, not converted.
- **Q3** Random-map pieces and planet tables: not converted.
- Undecoded fields that may matter later: the unit bytes 0x150, 0x19F,
  0x321; tile `kind` and `destroy`; `damaged = frame 254`;
  `ultra_equipment`; flag 0x200000; record header bytes 0x34 and 0x3C;
  the vehicle bytes 0x51E and 0x522.
