# RULES.md — how Chaos Gate plays

Every game rule the client needs, written once, as "what the client
does". Merged from the program code, the data files, in-game tests, the
manual and a fan walkthrough.

> **Private.** Derived from the user's copy, the manual and a fan
> walkthrough. Don't publish it.

**Source tags**
- `[code FUN_x]` read from WH40K.exe (`TD` = the Scenario Builder).
  Offsets in code tags are memory offsets (file + 4, `ORIGINAL.md` §4.4).
- `[data]` the original data files, now `../data/rules/`.
- `[game]` an in-game test by the user, with date.
- `[M]` the manual, `[F]` the fan walkthrough (`ORIGINAL.md` §2).
- **unverified**: a guess.
- **Which wins:** code/data > game test > walkthrough > manual. The
  manual was written before final balancing; the walkthrough author
  played the shipped game.

**Numbers in `../data` are not copied here.** Read them from
`rules/*.txt` (AP costs from `rules/game.txt [action_points]`, weapons
from `weapons.txt`, stats from `random_characters.txt` …). This file
gives formulas, and where other sources disagree with the data.

Open questions: `FEATURES.md`.

---

## 1. The game at a glance

- Turn-based squad tactics on a 3D grid, closer to X-COM than to the
  tabletop rules, with RPG-style levelling of each marine [F].
- The Ultramarines 2nd Company against the Word Bearers Chaos Space
  Marines, cultists and daemons led by Chaos Lord Zymran, over a
  15-mission campaign on Kimmerra III/IV, Barrien, Kreinaath and Daizann
  [M][data].
- Modes [M]: campaign (fixed story, optional side missions); single
  scenario (finished campaign missions, custom maps, saved random
  missions; player is always Ultramarines); random scenario (§18);
  multiplayer (§20, postponed).
- Difficulty [M]: Space Marine (easy), Veteran (normal, what missions
  were designed for), Hero (hard), Mighty Hero (Hero plus a single save
  slot overwritten when a character dies, a turn ends or the player
  quits). Difficulty changes reinforcement chance, enemy level and how
  smart the enemy plays.
- The game autosaves at the start of the player's turn [M].
- **Victory:** all objectives done. **Defeat:** every player character
  dead. No turn limits in the campaign [M]; custom missions may set one
  (§17). After winning, the player can stay to pick up items, then end
  the mission [F].

## 2. The battlefield and moving

- Grid of squares, 130 × 100 at full size, 7 levels [M][data].
  Recommended custom size 40–60 % [M].
- 8 facing and move directions [code].
- **Distance** = the largest of |dx|, |dy|, |dz| in squares (a diagonal
  counts 1) [code FUN_00446fc0].
- Terrain: tiles (floors, slopes, cliffs) and objects (walls, doors,
  windows, trees, crates, rubble). Each type has a move cost, a
  protection value (0–63), and blocks movement and sight per small cell
  (27 per square: 3 heights × 9 positions) [data]. Objects that block
  neither have little effect [M].

**Movement** [M][data; game for run −30]
- Walk and run cost per square (`walk`, `run` in `rules/game.txt`; 3
  and 2). Running gives −30 to hit this turn (§5.1). How a tile's
  `move_cost` adds to this is **unverified**.
- Turning costs per facing step (1); crouch and stand cost 2 each; open
  door 2; board or leave a vehicle 10.
- A crouching unit must stand before moving. Crouching makes a unit
  harder to hit behind cover [F].
- Terminators can't run or crouch [F].
- Moving a unit on overwatch cancels it [M].
- [F] says running gives 2 squares per AP and "about −40 %": wrong; the
  program numbers are used.

**Group moves** [M]: rally (all selected units go to one square);
formation (keep the starting shape as terrain and AP allow).

**Point saving** (option) [M]: a moving unit stops with enough AP left
for one shot.

**Jump packs** (assault marines) [M][F][data]
- A jump costs 10 AP and lands anywhere in range and in line of sight;
  the marine turns to face the jump.
- Fuel 120 per mission, 1 per square flown, at most 24 squares per jump
  (`jump_fuel`, `jump_distance` in `rules/game.txt`). Several jumps per
  turn while AP and fuel last [F]. ([F] says up to 120 per jump: wrong.)

**Vehicles** [F]: too bulky for narrow gaps; can't cross ground that
isn't level.

## 3. Turns and action points

- Sides take turns; each unit spends AP on any mix of actions [M].
- **Turn start** [code FUN_0044c2e0 case 3]: AP refilled to the
  maximum; then burning units lose `when_on_fire` (12) and broken units
  `when_broken` (18) AP; then rally tests (§10).
- Unused AP are lost, except through overwatch.
- **AP costs** are in `rules/game.txt` [action_points]; the game loads
  them at start-up, replacing its built-in values [code FUN_00471960].
  Read them, never hard-code them. The manual agrees on walk, run,
  crouch/stand, turn, open door, switch, pick up/drop, throw item (10),
  grenade (15), jump, board/leave, hand-to-hand (10), power (20), key
  (10). It differs on: medi-pack 20 (data 10), scanner 30 (data 15),
  unjam 25 (data 15) — **use the data**. The melta bomb (manual 20) has
  no entry in the data **unverified**. `half_turn` = 4: meaning
  **unverified**.
- Firing costs the weapon's own AP; an aimed shot doubles it (§5.1).
  Reload: by weapon type [M]. Apothecary heal and Techmarine manipulate:
  the cost is shown on the button [M]. Overwatch, rally and formation
  cost nothing.

**Overwatch** [M][F]
- Free to set. The unit keeps its remaining AP and spends them shooting
  at enemies that appear during the enemy's turn. Shown as an eye on its
  marker.
- Among units on overwatch, Initiative decides who fires first [F].
- `overwatch_minimum` = 35 in `rules/game.txt`: a minimum hit chance
  (threshold or floor: **unverified**).

## 4. Character stats

[M][F; code for modifiers]

| Stat | Meaning |
|---|---|
| Action Points (AP) | Actions per turn |
| Health | 0 = dead. Full again before each mission; in combat only medi-packs and the Apothecary restore it |
| Armour | Armour points, worn down by hits, not repaired during a mission (power 40, Terminator 110) |
| Ballistic Skill (BS) | Base % to hit with ranged weapons |
| Weapon Skill (WS) | % to hit in hand-to-hand |
| Strength (S) | Throw range = S ÷ 4 squares [code]; in melee, used if higher than the weapon's [M] |
| Toughness (T) | Resists damage (§6) |
| Initiative (I) | Strike order in melee; fire order on overwatch |
| Attacks (A) | Strikes per melee round |
| Leadership (Ld) | Break tests (§10) |

Also tracked per marine: missions, kills, experience, powers, honours.

- **Weapon modifiers:** every stat getter adds the modifiers of both
  carried weapons (ranged and melee slot) to the base stat [code
  FUN_0043ebf0 WS, FUN_0043ecd0 BS, FUN_0043ee90 Ld, FUN_0043f2f0 A,
  FUN_0043f460 terror, FUN_0043ef70 T]. Examples [F][M]: swords +10 I,
  Conciliator Power Sword +30 I, Righteous Fury Power Sword +2 A, Reaper
  Power Axe +20 AP, a pistol or Lightning Claws or the mechanical arm as
  a second weapon +1 A.
- **New characters** roll each stat evenly between the min and max of
  their type and level in `rules/random_characters.txt`; Health starts
  at max Health [code FUN_004486b0; TD FUN_0040CBA0]. Kill experience,
  attacks, fear/terror radius and terminator honours come from the same
  record. Map designers set placed units by hand, so map units can be
  outside these ranges.
- What a player sees [F]: a good starting marine AP 40+, Health 43+,
  BS/WS 60s, S/T 40s, I 40+, Ld 80s; a good Mighty Hero AP 56+ (max
  about 60), Health 80s+ (can pass 100), BS/WS 100+, S and T up to 60,
  I up to 80, Ld 90s+.
- **Promotion:** stats are re-rolled in the new level's range [code];
  Hero +1 Attack, Mighty Hero another +1; no stat gain in Terminator
  armour; Apothecaries rarely gain AP; sergeants are no better than the
  others [F].

## 5. Shooting

### 5.1 Hit chance

[code FUN_00444ea0 fire, FUN_00444db0 roll, FUN_00446fc0 chance,
FUN_004b3490 range bonus; **confirmed in game 2026-12-10**]

1. **Out of range → 0 %.** Guns: beyond maximum range. Thrown items:
   beyond Strength ÷ 4.
2. **Start:** BS + to-hit bonus of both carried weapons + the weapon's
   short-range bonus (within short range) or long-range bonus. Thrown
   items: no range bonus.
3. **Point blank:** distance ≤ `point_blank_range` (5): +`point_blank_
   bonus` (50). Chaos units (types 10–23) only when a further check
   passes (FUN_0048f090, **unknown**).
4. **Target:** a unit needs line of sight, else 0 %; −10 if a flag is
   set, probably crouching **unverified**. A vehicle or square needs
   sight or a clear path.
5. **Ran this turn: −30.**
6. **Aimed: +10** and double AP (some weapons exempt, FUN_004b3e10).
7. Clamp to 0–100. **Roll** 0–99; hit if below the chance.

**In-game check 2026-12-10** (Bolter: short 12, max 24, short bonus
+10, long 0; shooter BS 61):

| Situation | Distance | Shown | Formula |
|---|---|---|---|
| not moved | 11 | 71 | 61 + 10 |
| aimed (AP 20) | 11 | 81 | 61 + 10 + 10 |
| ran, aimed | 11 | 51 | 61 + 10 + 10 − 30 |
| ran | 11 | 41 | 61 + 10 − 30 |
| ran | 5 | 91 | 61 + 10 + 50 − 30 |
| ran | 6 | 41 | 61 + 10 − 30 |
| ran | 13 | 31 | 61 + 0 − 30 |
| not moved | 16 | 41 | 61 × visibility (a plant in the way, §5.2) |

The manual adds that range, weapon, cover and smoke modify the chance
[M]. [F] says aiming can multiply the chance by up to ~5: that is the
point-blank or range bonus showing.

### 5.2 The target cursor and the cover estimate

[code FUN_00447250 label, FUN_00456020 draw, FUN_004476b0 visibility;
game 2026-12-10]

The cursor shows `chance/wound`, AP cost and distance. Crossed-out
icons warn: shield = something in the way; eye = no line of sight;
scanner waves = out of range [F].

- **Visibility:** 4 lines of fire traced to the target at 4 heights
  (feet to head) with a budget of 1 (§5.3); visibility = lines that
  arrive × 0.25. A crouching target gets only the lower 2 lines, 0.5
  each.
- **Shown chance** = hit chance × visibility, rounded down.
- **Shown wound** = 100 × (1 − armour × 0.01) × (1 − (T − S + 30) ×
  0.01), not limited to 100 (so "/101" can appear). Only an estimate:
  the real Toughness roll is out of 60 (§6).
- In game: a cultist at 15 squares, BS 67: 67/101 clear, 50/101 behind
  plants (67 × 0.75).
- In melee mode the label shows plain WS (§7).
- **The real shot ignores visibility** (the roll has no visibility
  term; the label and the AI call FUN_004476b0, the fire action
  doesn't). Cover works physically instead (§5.3). Objects can sit on
  the real line without being on the 4 check lines, so the label may
  show no cover and a plant still takes the bullet.

### 5.3 The bullet's path

[code FUN_00499a40 launch, FUN_0047c020 tracer, FUN_0047c3a0 cell
cost, FUN_00462950 impact; not tested in game]

- **Fine grid:** each square is split into 3 × 3 × 3 small cells;
  objects, characters and vehicles each fill some of them.
- **Aim point:** on a hit, a small cell on the target's body
  (FUN_00445600; aimed shots may pick a body part, FUN_00445690
  **unverified**). On a miss, scattered: within point-blank range ±1
  small cell (stays in the target's square), further ±4 small cells
  (about a 3 × 3 square area); height clamped 0–20 (the fire action
  counts positions in thirds of a square: target × 3 + −3…+5, or 0…2
  within 5 squares; kept in the play area and levels 0–6).
- **Line:** from the shooter through the aim point and on, up to a
  maximum length per projectile type (table 0x873D58); stops at the
  map edge or above height 20.
- **Stopping power:** at launch roll the weapon's *Armor Penetration*
  dice: the bullet's budget. Every small cell crossed adds the cost of
  what is in it, and each thing is listed:

  | In the cell | Cost |
  |---|---|
  | Wall or object (4 layers) | its protection (0–63) |
  | Some layer 1–2 objects outside their solid mask | 1 |
  | Protection 0 | nothing, not listed |
  | A character | 30 |
  | A vehicle | 100 |
  | Another map item (table 0x8F4379) | its own value |
  | Certain small-cell positions (mask 0x7FE0100) | 10, **unknown** |

  The bullet stops when the total reaches the budget.
- **Impact:** the flight heads for the first character or vehicle
  listed, then **every** entry on the list is hit: characters (§6;
  dead ones skipped), vehicles (§12), other map items (FUN_00437910,
  not read), walls and objects (§8.3, with the same penetration roll;
  not for weapon type bytes 0x40, 0x45, 0x46, **unverified** which).
- Example, a plant of protection 10: roll 8 → stopped, plant damaged;
  10 → stopped, nothing; 20 → passes, plant destroyed. A bullet that
  gets through always breaks or damages what it passed (seen in the
  user's first game).
- So: strong weapons punch through plants and thin walls; a miss flies
  on and can hit someone else; a strong shot can pass through one
  character (30) and hurt a second **[follows from the code; not seen]**;
  a friend in the way takes the bullet.

### 5.4 Other shooting rules

- **Jamming:** a weapon that can jam jams when a roll 0–9999 is above
  `weapon_jam_percent` (9950 in the data; 9975 built in): about 1 shot
  in 200. The shot is lost; clear it from the inventory (unjam AP)
  [code FUN_00444ea0, FUN_00471960; M][F].
- **Sustained fire** [F][M]: some weapons (plasma, heavy bolter, storm
  bolter, assault cannon, autocannons) keep firing after the first shot
  at a reduced AP, same accuracy, while targets stay in the field of
  fire (no turning). Costs: §13.
- **Multi-shot** [F]: Storm Bolter and Combi-Bolter 2 shots, Assault
  Cannon 20 per volley.
- **Reloading** [M]: pick a clip in the inventory; empty clips are
  thrown away, partial ones kept; AP by weapon type.
- **Heavy weapons** [F]: no move-or-fire rule.
- **From vehicles** [M]: Rhino passengers shoot out of its sides and
  rear.
- **Weapon modes** [F]: Heavy Plasma Gun max power needs a full turn to
  recharge; combi-weapons have two modes; the Missile Launcher fires
  the missile type loaded.

## 6. Taking damage (characters)

**Dice lists** [code FUN_004d8ca0 load, FUN_004d8c50 roll; game
2026-12-10]. Weapons and powers have three lists: *Armor Dammage*,
*Character Dammage*, *Armor Penetration*. Each is a flat bonus, then up
to 11 dice; roll each die (1…size), add them and the bonus. A die of
size 0 ends the list. Examples: Bolter 1d10 / 6d10 / 4+1d6; Lascannon
6d20 / 3d40+5d10 / 9+3d6; Thunder Hammer 3d20 / 2d30+5d10 / 61+1d1. The
armoury cards show the highest possible character damage (Bolter 60)
[game]. Armor and Character Dammage are only used against characters;
Armor Penetration against vehicles, walls and bullet paths, never
against characters.

**A hit** [code FUN_00443d90 (in flight), FUN_004440d0 (direct, e.g. a
blow); not tested in game]
1. Health ≤ 0 → nothing.
2. Some states stop the hit: 0x10 (in flight), 0x0B / 0x09 / 0x0A —
   probably shields or powers **unverified**.
3. **Strength S** = the weapon's *Weapon Strength* (for a shot with no
   weapon source: (an attacker byte + 4) × 10, **unverified**).
4. **Toughness:** roll 0–59; below T − S + 30 → no harm (equal T and S
   = 50 %). State 0x12 cancels this save (in flight).
5. **Storm shield:** a unit whose melee weapon is 41 (Thunder Hammer and
   Storm Shield) skips step 6 on 50 % of hits.
6. **Armour:** roll the target's armour dice; armour **holds** if below
   its current armour points. Unless the shield triggered (or the
   target is a daemon type 17–20 on a direct hit), the *armour damage*
   roll comes off the armour points; any excess past 0 is the overflow.
   (Where the armour dice come from: the armour block, protection 60
   once or twice — 1d60 vs 2d60 is **unverified**.)
7. **Health loses:** armour failed, no shield → the full *character
   damage* roll; armour held → only the overflow; failed with shield →
   nothing. With state 0x11 (in flight) a held or shielded hit takes
   the full roll.
8. Health ≤ 0 → dies: death cue, squad update (§10), weapon-specific
   death animation (Melta Gun 7, plasma weapons 8/9/44/54, Lascannon 12,
   Multi-Melta 13), a dead-body canister with its items.

[F]: lesser daemons don't suffer armour wear; the Bloodthirster does
but has Terminator-grade armour; Horrors have no armour. Pink Horrors
split into two Blue Horrors when killed [M].

**Healing** [M][F]: a medi-pack heals 25–45, only its carrier. The
Apothecary heals an adjacent marine it faces, AP shown on the button,
unlimited. Armour can't be restored during a mission.

**Banishing daemons** [code FUN_004a0640; which power or weapon uses it
**unverified**, probably Destroy Daemon §11]: only on types 16–22.
Attacker rolls 2d60 + 10 × (stat at mem +0x132, + 1); the daemon d60 +
Bloodthirster 100 / Lord of Change 70 / Flesh Hound, Flamer 20 /
Bloodletter, Horrors 10. Attacker ≥ daemon: the daemon dies. Daemon
more than twice the attacker's: 1–3 backlash hits.

## 7. Hand-to-hand combat

[code FUN_00446540 attack, FUN_00467e40 / FUN_00468240 combat group;
hit roll and order **confirmed in game 2026-12-10**]

- Range 1; the Bloodthirster's whip reaches 3 [F].
- **To hit:** rand(100) ≤ WS (with weapon modifiers). No range,
  running, aiming or visibility term; the defender can't lower it. The
  label shows plain WS [game].
- **Order:** each unit makes all its strikes (its Attacks), then the
  next. An attacker with 3 attacks strikes 3 times before the defender
  answers [game]. **The defender always strikes back, even at 0 AP**
  [game]. Initiative decides who strikes first [M][F] (how, in code:
  **unverified**).
- A round costs `hand_to_hand_round` AP (10 in the data; 15 built in).
  Extra attackers joining need and pay it; the defender's reply doesn't.
  Rounds repeat until one side dies, breaks, or the attacker runs out of
  AP [F].
- **Animation:** one of two strikes (0x19 or 0x1A) 50/50; the
  Bloodthirster picks by weapon.
- **After the roll:** a miss plays the melee weapon's miss sound; a hit
  goes through the shot path from the attacker's square (§5.3), then §6
  with the melee weapon's dice. Strength replaces weapon strength if
  higher [M] (in code: **unverified**).
- **Two weapons** [F]: a pistol plus a melee weapon (or Lightning Claws,
  or the mechanical arm) +1 Attack, the extra strike with the melee
  weapon.
- **Gang-up** [F]: 2nd attacker +1 attack, 3rd +2. Up to 32 attackers on
  one defender ("Too many attackers on one defender") [code].
- Being attacked causes a break test (§10). Vehicles can't fight in
  melee [F].
- Unknown constants near the AP value: 2, 10, 10, 20, 40, 120, 24
  (switch 2, key 10, board 10, sounds 20/40, jump fuel 120, jump
  distance 24, fly frames 5 — the next `game.txt` entries in order;
  inferred).

## 8. Grenades, blasts and breaking things

### 8.1 Throwing and bombs [M]
- Throw grenade: primes it; it explodes on landing. Throw item: no
  explosion. Range S ÷ 4.
- **Melta bomb:** placed at the unit's feet; timer in half turns (0 at
  once, 1 end of your movement, 2 end of the enemy's; odd = end of your
  turns, even = end of theirs). Hits like a meltagun with a blast.

### 8.2 Special grenades and missiles [M][F]
- Blind: smoke that blocks sight and jams sensors (scanner white dots);
  the missile covers radius 5.
- Anti-plant: destroys all vegetation in the blast.
- Rad: a lasting, invisible field that hurts anyone crossing it
  (scanner green dots).
- Vortex: destroys everything in its blast; one in the campaign [F].
- Stasis: frozen targets lose all AP but can't be damaged (a vortex
  still removes them).
- Haywire: knocks out vehicles, Dreadnoughts and Terminators' systems;
  [F] saw it destroy Dreadnoughts and Predators but not stop Chaos
  Terminators. Penetration always 62.

### 8.3 Breaking walls and objects
[code FUN_0045f1a0 from blast code FUN_00498b70 and shots]
- A blast rolls penetration once and applies it to all 4 sides of each
  cell it reaches.
- Penetration **greater** than the wall/object's protection destroys it
  (its destroyed tile, which can chain to neighbours); **lower** turns
  it into its damaged tile, if any; **equal** does nothing.
- Thunder Hammer and Haywire Grenade (62) break almost anything.
- Which weapons break plants, trees, metal and stone, and the frames
  shown: `rules/destroy.txt`.

## 9. Fire

[code FUN_0046e900, FUN_0044c2e0; d60 taken as 1–60; not tested in
game]
- Flame weapons (flamers, Hellfire, Flamer daemons) touch a unit: d60
  ≤ 30 → a normal hit from the flame weapon (§6); a separate d60 ≤ 30
  → **catches fire**, unless it is a Flamer daemon (type 20) or already
  burning.
- Catching fire: morale state 3, loses `when_on_fire` (12) AP at once,
  a fire effect attached, sound 0x39F.
- While burning: d60 ≤ 40 → another fire hit; otherwise the fire may go
  out (state 0).
- A burning unit can't be controlled, like a broken one (§10), and
  loses 12 AP at each turn start.
- [F]: fire is the most common reason a marine panics; Holocaust never
  set anyone burning in the walkthrough author's game.

## 10. Morale

[code FUN_0044dde0 test, FUN_0044dca0 rally, FUN_004a4260 squad
leadership; 2d60 = two dice 1–60; not tested in game]

**State** (mem +0x148): 0 steady, 1 shaken (our name), 2 broken, 3
burning.

**The test**
1. Never tests: daemons (types 16–22), units already broken, units for
   which virtual function +0x7C is true (**unknown**).
2. Target = the higher of the unit's own Leadership and the squad's
   best nearby: for each squad member, the best Leadership of any living
   character within 5 squares (distance < 6); members within 5 squares
   of each other share the best value. Whether enemies count is
   **unverified** [M agrees: "highest Leadership within 5 cells"].
3. Roll 2d60; **above** the target fails: steady → shaken (cultists
   straight to broken); shaken → broken, which costs `when_broken` (18)
   AP at once and clears queued orders.
4. Any failure also clears the unit's reaction to enemies coming into
   view (probably no reaction fire while shaken, **inferred**).
5. Player units say "FailedBreakTest".

**Causes** (each at most once per turn per cause):

| Cause | Who tests |
|---|---|
| A squad member dies | every remaining member |
| Attacked in hand-to-hand | the unit attacked, once per attacker per turn |
| Seeing a terrifying enemy | each enemy within its terror radius that can see it |

Fear and terror radii come from `random_characters.txt` plus weapon
modifiers: lesser daemons fear 1, Greater Daemons terror 8 [data].

**Rallying** (own turn start, after AP refill): shaken and broken units
roll 2d60; **below** the target rallies (steady, "Rally" line);
otherwise "FailedBreakTest". Still broken → −18 AP; shaken has no
penalty. A roll equal to the target neither fails nor rallies. Morale
is reset at deployment, and for reinforcements.

**While broken or burning:** can't be selected (FUN_004837b0), skipped
by next/previous unit, portrait click selects the next unit, an action
in progress stops, no move voice line, a special map icon (0x1F). No
flee routine exists: a broken unit stands until it rallies
**[inferred]**; it can still be shot and attacked.

[F]: marines rarely break; minor daemons almost never make them run.
The Purity Seal rewards 5 missions without failing a test [M].

## 11. Psychic powers

**Who** [M]: Librarians, Chaos Sorcerers, the Lord of Change.

**Casting** [M][F]
- Each turn a psyker gets a random 1–6 force points [F].
- A cast costs its force points + 20 AP; keep casting while both last.
- Lasting powers drain their force points each turn until nullified
  (Nullify button), recast, or the psyker dies. Durations in
  `rules/powers.txt`: instant / until nullified or recast / one turn /
  until nullified or psyker dies [data].
- Casting can fail. Chance by psyker level vs power level [M] (not
  found in the code yet):

  | Psyker | L1 power | L2 | L3 |
  |---|---|---|---|
  | L1 | 80 % | 60 % | 40 % |
  | L2 | 90 % | 80 % | 60 % |
  | L3 | 100 % | 90 % | 80 % |
  | L4 | 100 % | 100 % | 90 % |

- Targeted powers need range and sight; teleports work by line of sight.
- **Learning** [M]: one new power per Librarian level (up to 4), chosen
  when first configured and after a level-up.
- Powers known at creation [code TD FUN_0040CEF0]: librarian and
  sorcerer learn level + 1 different random powers from 0, 1, 3, 5, 6,
  22, 23, 24; the Lord of Change learns 22, 23, 24.
- Shown power name = interface text 0xD75E + power number [code].
- Powers use the same three dice lists as weapons (§6).

**Librarian powers** (range / force points / level from [M]; S / max
damage / max vehicle penetration from [F]; check against
`rules/powers.txt`)

| Power | Rng | FP | Lv | Effect |
|---|---|---|---|---|
| Assail | 24 | 1 | 1 | Knocks one enemy back a square [F] |
| Scan | 36 | 1 | 1 | Shows all enemies within 36 until turn end, through walls |
| The Gate | 18 | 1 | 1 | Portal pair; any unit walks through on its own AP |
| Teleportation | 24 | 1 | 1 | Moves the Librarian |
| Psychic Shield | 0 | 1 | 1 | Some protection, Librarian only |
| Scourging | 24 | 1 | 1 | Never misses. S40 D60 VP19 |
| Purge Psyker | 36 | 1 | 1 | Duel vs an enemy psyker: dies or unharmed |
| Aura of Fire | 0 | 1 | 1 | Librarian much harder to hurt (armour still wears); burns melee attackers |
| Aura of Fortitude | 9 | 1 | 1 | Friends within 9 resist powers (weak) [F] |
| Hellfire | 24 | 2 | 2 | Fire pillar, radius 2 at the base; sets alight. S60 D90 VP20 |
| Displacement | 18 | 2 | 2 | Moves friends in a 2-square area, no AP for them |
| Machine Curse | 24 | 2 | 2 | Area 2: enemies can't shoot; vehicles (and [F] Terminators) can't move |
| Quickening | 6 | 2 | 2 | Doubles Attacks; [M] also movement, [F] +25 AP |
| Strength of Mind | 6 | 2 | 2 | Friends within 6 protected from powers [F] |
| Iron Arm | 3 | 2 | 2 | [M] doubles S and T; [F] S × 2 (max 100), T +20 |
| The Salamander | ≤30 | 2 | 2 | Spectral beast burning a trail |
| Destroy Daemon | 24 | 2 | 2 | Banishing roll (§6); backlash on big failure |
| Lightning Arc | 24 | 3 | 3 | Jumps to the nearest unit only if the target dies. S60 D90 VP27 |
| Smite | 3 [M] / 24 [F] | 3 | 3 | Area 2, all or nothing |
| Holocaust | 12 | 3 | 3 | Flamer-like hit on everything within 12, own side included |
| Vortex | ≤18 | 3 | 3 | Moving vortex (radius 2) destroys all it touches; can stop early on an obstacle |
| Storm of Wrath | 12 | 3 | 3 | Enemies within 12 pass Leadership or can't move (can shoot) |

**Chaos sorcery** (Sorcerers, Lord of Change): Pink Fire of Tzeentch
(6, 1 FP, L1; S60 D60 VP24); Bolt of Change (12, 2, L2; S120, a hit
that gets through kills; VP24); Tzeentch's Fire Storm (24; [M] 2 FP L2,
[F] 3 FP L3; radius 6, S70 D60, no effect on vehicles, doesn't set
alight; the manual's "draws Pink Horrors back" not seen). Chaos
Sorcerers can also cast Hellfire, Lightning Arc, Assail, Machine Curse
and Scan [F].

## 12. Vehicles

**General** [M][F]
- No Health: a hit fails to get through, or gets through and rolls on
  a damage chart. Armour doesn't wear. Most small arms can't hurt heavy
  vehicles.
- Unlimited ammo; weapon AP differs from infantry versions; no melee;
  mediocre aim. AP 60, Land Speeder 90 [F].
- Up to 3 vehicles per mission; in the campaign only Kruger assigns
  them and a lost one may not be replaced [M].
- **Rhino** [M]: carries 10 power-armoured or 5 Terminators; board and
  leave from the 3 squares behind it (10 AP); can be pre-loaded (whole
  squads, special characters one by one); passengers shoot out of the
  sides and rear; the only configurable vehicle.
- Weapons [M][F]: Rhino twin-linked bolters (as a Combi-Bolter);
  Predator Autocannon (20 AP, range 72, blast 1, S70 D80 VP26 [F]) +
  turret bolter; Land Speeder Heavy Flamer + Multi-Melta; Ultramarine
  Dreadnought Assault Cannon + Missile Launcher (frag only), firing
  either puts both in sustained fire (12 AP instead of 30) [F]; Chaos
  Dreadnought twin Heavy Bolters + Thunder Hammer.
- Armour by side: `rules/vehicles.txt` ([F] and [M] agree with it,
  e.g. Rhino hull 20 front / 18 elsewhere, tracks 15, turret 12).

**A hit** [code FUN_004b01e0, FUN_004aed70, FUN_004af080; not tested
in game]
1. **Side:** the shot's direction against the vehicle's facing in 8
   steps; a diagonal is rounded 50/50 to a neighbour; side = step ÷ 2
   (sides 0–3 as in the data; 0 probably the front **unverified**).
2. **Location:** roll 1–6:

   | Type | 1 | 2 | 3 | 4 | 5 | 6 |
   |---|---|---|---|---|---|---|
   | Rhino | tracks | hull | hull | hull | hull | turret |
   | Predator | tracks | hull | hull | turret | turret | turret |
   | Land Speeder | turret* | turret* | hull | hull | hull | hull |
   | Dreadnought | legs | left arm | right arm | body | body | body |

   \*The Land Speeder's "turret" armour is 0 in the data, so a third of
   hits always get through.
3. **Penetration:** roll *Armor Penetration*; it gets through only if
   **greater than** that part's armour on that side (a Bolter, 5–10,
   never hurts a Rhino; a Lascannon, 12–27, usually can).
4. **Damage chart:** roll 1–6 (if the vehicle is still active):
   - **Rhino** — tracks: 1–2 slowed, 3–6 immobilised. Hull: 1
     immobilised; 2–4 half chance immobilised plus a crew effect
     (FUN_004aef30, **unknown**); 5–6 crew effect, then destroyed.
     Turret: 1–2 gun damaged; 3–5 gun destroyed; 6 gun destroyed and
     roll on the hull chart.
   - **Predator** — tracks as Rhino. Hull: 1–3 half chance gun
     destroyed, then half chance immobilised; 4–6 destroyed. Turret:
     1–2 gun damaged; 3 gun destroyed; 4–6 destroyed.
   - **Land Speeder** — "turret": 1–3 destroyed, 4–6 gun destroyed.
     Hull: 1 first gun destroyed; 2 second gun destroyed; 3 slowed; 4–6
     destroyed.
   - **Dreadnought** — legs: 1–2 slowed a little, 3–4 more, 5–6
     destroyed. Each arm: 1 arm slowed; 2 weapon damaged; 3–5 weapon
     destroyed; 6 weapon destroyed and roll on the body chart. Body: 1
     legs and arms slowed; 2 six stats halved (probably BS, WS, S, T,
     Ld, AP **unverified**); 3–4 immobilised and arms slowed; 5–6
     destroyed.

   "Slowed" = a speed factor of 1.5 or 2.0 (probably a cost multiplier
   **unverified**); immobilised = −1. A damaged gun hit again is
   destroyed. Each result shows a message (text 0xD307–0xD32C,
   0xD77C).
5. **Destroyed:** handled like a killed unit; the wreck stays.

Shots in flight use a sibling routine (FUN_004a3dc0), not read.
Haywire grenades are the quickest way to kill a Predator or Dreadnought
[F].

## 13. Weapons

All weapon numbers are in `rules/weapons.txt`; the client reads them
from there. Weapon numbers follow the file order (0 = Bolt Pistol).

**The manual's columns** are these data fields [data, 157 of 185
values agree]: Max. Range = `Maximum Range`; "Armor Penetration" =
`Weapon Strength`; Max. Character Damage = the character damage list
added up; Max. Vehicle Armor Pen. = the penetration list added up;
Blast Radius = `Blast Radius` + 1 for most grenades and flamers (255 =
none; equal for melta missile and bomb). Which value the game uses as
the radius is **unverified**.

**Where the manual differs from the data** (manual / data; the data is
used): Hand Flamer, Flamer strength 40/50; Heavy Flamer 50/60; Plasma
Gun 60/70; Melta Gun vehicle pen. 24/20; Krak Missile 26/24; Lascannon
26/27; Multi-Melta character damage 190/290; Thunder Hammer and Storm
Shield vehicle pen. 100/62; Crozius Arcanium strength 50/70, vehicle
pen. 17/19; Force Axe vehicle pen. 17/36; Serpents Breath Flamer range
16/8, strength 40/60, damage 60/70; Purifier Hand Flamer range 8/6,
strength 40/60, damage 60/70; Nova Storm Plasma Pistol range 21/18;
Reaper Power Axe strength 50/60; Liberator Power Axe vehicle pen.
27/19; Righteous Fury Power Sword strength 70/50; Rad Grenade strength
70/55. The walkthrough mostly matches the data. 30 data entries are not
in the manual (Terminator and daemon melee weapons, vehicle weapons,
MK1 plasma weapons, single grenades and missiles).

**Not in the manual's tables** (walkthrough; check against the data):

| Weapon | Sustained AP | Other |
|---|---|---|
| Plasma Pistol, Nova Storm | 6 | |
| Plasma Gun, Star Thrower | 6 | low ammo |
| Heavy Bolter | 4 | |
| Storm Bolter | 6 | 2 shots, 100 rounds |
| Assault Cannon | 5 | 20 shells per volley, 2000 rounds |
| Reaper Auto-Cannon (Chaos) | 4 | |
| Combi-Bolter (Chaos) | — | 2 shots, no sustained fire |
| Missile Launcher | — | 28 AP, 5 missiles per clip |

Relic weapons (Master Crafted, Serpents Breath, Star Thrower, Nova
Storm, Purifier, Vindicator, Juggernaut, Reaper, Conciliator,
Liberator, Righteous Fury) are found during the campaign. Melee weapons
have range 0/1 (whip 0/3) [data].

## 14. Equipment and inventory

[M][F]
- One ranged and one melee weapon, plus the loaded clip and 12 slots
  for clips, grenades and equipment. Tactical and Devastator marines
  always have a combat knife. A character never drops its only weapons.
  Terminators carry no extra items.
- Inventory actions: drop 4, throw item 10, reload by weapon, clear jam,
  throw grenade 15, place melta bomb, scanner, medi-pack, key (AP from
  the data, §3).
- **Scanner:** range 30; shows all life, vehicles, blind smoke and
  radiation, even unseen, without height. Blue dots Ultramarines (blue
  squares their vehicles), red dots Chaos (red squares vehicles),
  yellow dots daemons, green radiation, white blind smoke.
- **Keys** open specific locked doors; enemies carry them at mission
  start.
- **Finding items:** loose, in crates, piles and on bodies; any marine
  able to use an item can pick it up. Unused finds go to the armoury
  after the mission.
- **Armoury stock** is rolled once per campaign from `rules/armoury.txt`
  (by difficulty 0–3, or the random-campaign table): 128 dice lists (88
  weapons, 34 clips and grenades, 6 armour suits) [code FUN_00492580].

## 15. Units

**Ultramarine company** [M][F]
- 8 squads of 5: 1 Terminator, 5 Tactical, 1 Devastator, 1 Assault. Up
  to 3 squads per mission; some unlock when Kruger allows.
- 10 special characters: Captain, Chaplain, 2 Apothecaries, 2
  Techmarines, 4 Librarians; at most one of each type per mission.
- Dead marines are never replaced [F]. Swap marines between squads by
  drag and drop; only Crux Terminatus holders join the Terminators;
  special characters can't move.

**Squad rules** (what the equip screen enforces; the lore text
differs) [M][F]; default weapons in `rules/squad_weapons.txt`:
- Tactical: 5 Bolters + knives; one may take one special (Flamer,
  Plasma Gun, Melta) or one heavy weapon. Any items.
- Devastator: Bolters + knives, one Heavy Bolter by default; any two may
  carry heavy weapons; no specials.
- Assault: Bolt Pistol + Chainsword, jump packs; any may change pistol
  and melee weapon.
- Terminator: Storm Bolter + Power Fist, armour 110; one Assault Cannon
  and one Heavy Flamer at most; melee swaps to Power Sword, Chain Fist,
  Power Fist, Lightning Claws, Thunder Hammer & Storm Shield. No items;
  can't run or crouch.
- Special characters' weapons can't change; their items can.

**Special characters** [M][F]: Captain Kruger (Plasma Pistol + Power
Sword, starts Mighty Hero, final mission only); Chaplain (Bolt Pistol +
Crozius, starts Hero, second-last mission, no special ability);
Librarian (Bolt Pistol + Force Axe, powers); Apothecary (Bolt Pistol +
medical kit, fights with the pistol, heals); Techmarine (Bolt Pistol +
Power Axe + mechanical arm, 3 attacks at start, 5 as Mighty Hero;
manipulates control panels when adjacent and facing).

**Chaos** [M][F]
- Cultist: laspistol, grenades; weak; breaks at the first failure.
- Word Bearers Chaos Marine: squads of 5, Bolters; two may carry a
  Flamer, Meltagun, Plasma Gun or heavy weapon; same stats as Space
  Marines. Ranks Marine, Aspiring, Mighty, Exalted Champion. A
  stationary Chaos Marine fires several Bolter shots.
- Khorne Berzerker: Bolt Pistol + Chain Sword (swaps to Hand Flamer or
  Plasma Pistol, Chain Axe, Power Axe, Power Fist); charges into melee.
- Chaos Terminator: Combi-Bolter + Power Fist (swaps to Combi-Flamer,
  Combi-Melta, Reaper Autocannon, Chain Fist, Power Axe, Chain Axe).
- Chaos Sorcerer: Bolt Pistol + Chain Sword, powers; ranks Sorcerer,
  Champion, Master, Lord.
- Chaos Chaplain: Bolt Pistol + Power Sword.
- Chaos Lord Zymran: Plasma Pistol + Power Sword; killing him ends the
  final mission.
- Vehicles: Chaos Rhino (custom only), Predator, Dreadnought.

**Daemons** [M][F; code]: never test morale; lesser daemons cause fear
(1), Greater Daemons terror (8). Bloodthirster (axe + whip reach 3,
Terminator-grade armour); Bloodletter (Hellblade); Flesh Hound (fast,
melee only); Lord of Change (casts, strong in melee); Flamer of
Tzeentch (ranged flame, can't burn, closes to flame range); Pink Horror
(no armour, splits into two Blue Horrors); Blue Horror.

## 16. Campaign

**Flow** [M]
- Between missions: the Cathedral Bridge (briefing, squad selection,
  equipping, vehicle setup, options/save, enter combat). Kruger decides
  which squads, special characters and vehicles are available (the
  map's `allow_*` flags).
- Targets of opportunity: optional side missions shown as planets; the
  main mission is the rightmost, and choosing it skips the rest.
- Health is full before each mission; the dead stay dead.
- Final mission [F]: waves teleport in; Zymran and an Autocannon
  Terminator wait behind a door until enough enemies die.

**Experience** (`rules/experience.txt`; [F] agrees): mission 25, combat
125 ([F]: seemed to count only ranged attacks), objective 50 (only the
marine who did it), ranged hit 10, melee hit 15, power 30, tech/heal
action 30, kill reward per enemy. Misses earn nothing. [F]'s Flesh
Hound kill reward is 228; the data says 342.

**Ranks:** 0 / 500 / 1800 / 3500 XP (data and [F]; the manual's 0 /
1000 / 2300 / 3600 is wrong). Marine → Veteran → Hero → Mighty Hero;
Librarians Lexicanium → Codicier → Epistolary → Chief Librarian. One
promotion per mission [F].

**Honours** (data and [M][F]): Crux Terminatus (Veteran+ with 5 kills
in one mission; needed for the Terminator squad); Marksman (10 hits in
one mission); Imperial Laurel (completing an objective; data: 1
mission); Purity Seal (5 missions without failing a break test).

**Debriefing** [M]: per marine total and mission XP, honours, kills,
accuracy, stats after promotion; the dead shown with a skull.

## 17. Missions: objectives, triggers, reactors

Game rules carried by maps; the client runs them. Record fields:
`DATA.md` §7.

- **Setup** [M]: title, briefing, which squads, heroes and vehicles the
  player may bring.
- **Ending** [M]: which side wins, optional turn limit, "secure area"
  (kill all enemies), "must leave map". Instant-victory/defeat
  objectives override these.
- **Limits:** the manual says "at most 9 squads and 12 vehicles for
  both sides", but every campaign map has 8–20 Chaos squads, so it
  probably limits the player's squads **unverified**. At most 4
  vehicles in any map [data]. The editor checks none of this [code TD].
- **Per character:** AI type; level and chance to appear per
  difficulty; alternative start squares picked at random [M].

**Objectives** [M]: on a square (get to), a character (get next to
within radius, or kill), an object (get to, destroy, manipulate, pick
up), an item (pick up). Settings: AP needed, radius, who must do it,
experience, alt-destroy (if the right character died, anyone
destroying it still counts, with its own XP). Results: instant victory,
instant defeat, one of several goals met, text and/or sound. Primary
ones must be done.

**Triggers** [M]: button (optional single use); proximity (radius,
optional sight, single use); turn (after N turns, once or repeating);
character (proximity, death, first hit); minimum enemies (Chaos numbers
below Min; with a reinforcement reactor, Max caps squads made); key (a
key item unlocks door locks; enemies carry all keys at the start);
destroy object [data].

**Reactors** [M]: door lock (can start locked); generic reinforcement
(one squad per activation: type, level, AI, from a limited pool);
premade reinforcement (a squad or vehicle placed in the map) [data];
information (text and/or sound or speech); trap (§17.1).

**Links:** many triggers to one reactor or one to many; "activate" (do
it now) and "enable" (switch it on).

**Other markers:** building blackout (hides interiors; in no campaign
map); ambient sound markers (one global loop per map; a global override
within a radius while visible, e.g. indoors; local sounds with radius,
volume and optional falloff; random sounds between a min and max
interval).

### 17.1 Traps

[code FUN_0048c820 activation, FUN_0048d210 trap; not tested in game]
1. If "one shot per turn" and it has fired this turn: nothing; else
   mark it fired.
2. Range: the trap weapon's maximum range; weapons 62–71 (probably
   thrown items) always 8.
3. Aim: auto-targeting on (and facing ≠ 8) picks a target
   (FUN_0046ff00), no shot if out of range; facing 8 fires at its own
   square, like a mine; otherwise straight along its facing for the
   full range.
4. Fire from its own square with its own tiles briefly removed: weapons
   62–71 through the blast launcher (FUN_00461c60), others the normal
   shot (FUN_00462180); then §5.3 and §6/§8/§12.
5. No to-hit roll: the aim point is the target square.

Land mines appear only as editor menu text; not traced.

**Map advice from the manual:** at least three routes to any place;
buildings with more than one entrance and a reason to enter; no tall
walls or hills on the hidden back side.

## 18. Random scenario generator

[M]
- Map: size, hill height/width/density, small-object and large-object
  density, "random all", vehicle-friendly terrain, scattered weapons
  and crates.
- Terrain: Swamp, Arctic, Lava, Forest, Industrial, Wasteland, Jungle.
- Missions: Secure Area, Assault, Search and Destroy, Head Hunter,
  Resupply Raid.
- Player force: squads, special characters, vehicles, skill level.
- Enemy difficulty 1–10: max squads 4,4,4,4,5,5,5,6,6,6. Enemy types per
  level (a **guess** from a damaged table): Cultist 1–3, Word Bearers
  1–10, Berzerkers 3–10, Chaos Terminators 5–10, Chaplain 3–10,
  Sorcerer 4–10, Lord 5–10, Bloodthirster 8–10, Bloodletter 4–10, Flesh
  Hound 5–10, Lord of Change 8–10, Flamer 5–10, Pink Horror 4–10.
- AI role mix per Chaos squad type and start quadrants:
  `rules/random_ai.txt`.

## 19. Enemy AI

[data; the AI code is not read]
- Each Chaos unit gets a role: sniper, standing guard, patrolling guard,
  spotter, scout, assault, reserve, flesh hound (`random_ai.txt`).
- Each unit type ranks its 18 options 1–18 (shoot, melee, grenade,
  aimed shot, seek cover, overwatch, cast, jump …) (`ai_weights.txt`);
  how they are used is **unverified**.
- Target priorities (`game.txt`): special character 12, vehicle 12,
  Terminator 8, heavy weapon 8, marine 4, cultist 1.
- Difficulty changes enemy skill and smarts [M].
- Seen in play [F]: Chaos Marines fire several shots when stationary;
  Berzerkers charge; Flamers chase to flame range; sorcerers often
  throw grenades or shoot pistols; enemies throw many grenades;
  reinforcements teleport in.

## 20. Multiplayer (postponed)

Not to be built now (`CLIENT.md` §1). [M]
- Up to 4 players, Ultramarines or Chaos; the last side with units
  wins. The host picks the map and allows or forbids squads, heroes,
  vehicles, weapons.
- 2 players: 3 squads, 5 special characters, 3 vehicles each; 3–4
  players: 2, 3, 2. Per-type caps (1 Terminator squad, 3 Tactical, 2
  Assault, 2 Devastator; 3 Word Bearers, 2 Berzerkers, 3 Cultist
  squads; one of each special character and daemon; 2 of each vehicle).
- Up to 6 start points. Librarians choose 4 powers at once.
