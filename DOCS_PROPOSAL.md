# Proposal: a smaller set of project documents

Written 2026-12-12. **This is a proposal only.** No existing file has been
changed. Once you approve it (or change it), the move can be done in a
few small steps (§7).

---

## 1. In short

**Today:** 9 files, about 264 KB (roughly 66,000 words' worth of tokens).
An agent is told to read `AGENTS.md` and `DESIGN.md` before every task,
and that alone is about 110 KB. Most of `DESIGN.md` describes the
*original* game's byte layouts, which the client never reads.

**Proposed:** 7 files, about 165 KB in total. An agent reads about 25 KB
before a task and opens the rest only when the task needs it.

| New file | Replaces | What it answers | Read when | Size now → new (estimate) |
|---|---|---|---|---|
| `AGENTS.md` | `AGENTS.md` | How do I work here? | Always | 3.5 → 3.5 KB |
| `MODLOG.md` | `MODLOG.md` | What changed, and how was it tested? | Latest entries, always | unchanged |
| `CLIENT.md` | DESIGN §6, `RESEARCH.md`, drawing parts of `EDITOR_SPEC.md` | What have we decided, and how is the client built? | Always | ~25 KB → ~20 KB |
| `FEATURES.md` | `FEATURES.txt`, every "open questions" list | What do we build next, and what is still unknown? | When picking or finishing work | ~35 KB → ~24 KB |
| `RULES.md` | `GAME_MECHANICS.txt`, DESIGN §5, FINDINGS §5 | How does the game play? One entry per rule | When building a game rule | ~110 KB → ~55 KB |
| `DATA.md` | `MAP_FORMAT.md`, the meaning of fields in DESIGN §4 | What is in `../data`, and what does each key mean? | When loading data | ~60 KB → ~35 KB |
| `ORIGINAL.md` | `FINDINGS.md`, `EDITOR_SPEC.md` Part 1, DESIGN §2–4 byte layouts | How the 1998 files are laid out (evidence only) | Only to check a claim | ~70 KB → ~30 KB |

The idea behind it: **one fact lives in one place.** Other files point
to it and don't repeat it.

---

## 2. What is said more than once today

I read every file in full. These topics appear in several places, often
in slightly different words:

| Topic | Where it appears now |
|---|---|
| Action point (AP) costs, manual against data | FINDINGS §5.1, DESIGN §5 intro, DESIGN §5.13, GAME_MECHANICS §3 and §14 and §22, FEATURES D/E |
| Rank thresholds (500/1800/3500 against the manual's 1000/2300/3600) | FINDINGS §5.4, DESIGN §5 intro, GAME_MECHANICS §16 and §22, FEATURES P12 |
| Ranged hit chance | DESIGN §5.1, GAME_MECHANICS §5, FEATURES G1 |
| Damage to characters | DESIGN §5.2, GAME_MECHANICS §6, FEATURES H1 |
| Morale and fire | DESIGN §5.9–5.10, GAME_MECHANICS §9–10, FEATURES I5/I7 |
| Weapon jamming (about 1 shot in 200) | DESIGN §5.1 **and** §5.6, FINDINGS §5.3, GAME_MECHANICS §5 |
| Weapon stats, manual against data | FINDINGS §5.3, DESIGN §5.12, GAME_MECHANICS §13 and §22 |
| Character stat ranges | FINDINGS §5.2, GAME_MECHANICS §4 |
| Character type numbers | DESIGN §4.3 (table), §4.4 (squad types, new character table), §4.5 (animation groups), §5.10 (in hex) |
| Map square layout (art slots, flags, cut-away) | DESIGN §4.1, EDITOR_SPEC §1.3d, §2.1, §2.2, MAP_FORMAT §5 |
| Where a picture goes on screen (the placement formula) | EDITOR_SPEC §1.3c and §2.2, DESIGN §4.5, RESEARCH §3 |
| Drawing order | EDITOR_SPEC §1.3d, RESEARCH §3 |
| Mission marker tokens | EDITOR_SPEC §1.3d step 4, DESIGN §4.5 |
| Map header | DESIGN §4.1 **and** §4.4 |
| List of original files | FINDINGS §2–3, EDITOR_SPEC §1.1, DESIGN §5.13 |
| Your decisions | AGENTS rules, DESIGN §6.1–6.3, FEATURES header, MAP_FORMAT §1/§4/§6/§9 |
| Open questions | DESIGN §5.11 and §6.5, FEATURES X and Y, GAME_MECHANICS §22, EDITOR_SPEC §1.5, FINDINGS §6 (seven lists) |

---

## 3. Mistakes and out-of-date statements found while reading

These would be fixed during the move. Each one should be checked, not
just copied.

1. **Mixed offset styles.** Some byte positions are *file* offsets and
   some are *memory* offsets (memory = file + 4), and often the text
   doesn't say which. Example: morale state "char +0x148" (DESIGN §5.10,
   memory, so file 0x144) sits next to armour type "0x148" (DESIGN §4.3,
   file). Proposal: always give file offsets and say so once.
2. **Byte 0x19F.** DESIGN §4.3 calls it unknown, §4.4 says the editor
   sets it to a random 0–5, and §5.1 says it is the crouch state (= 1).
   These can't all be right as written. Probably one of them is a memory
   offset. Needs a check.
3. **Hand-to-hand AP 15 or 10.** DESIGN §5.5 says "probably 15"; §5.7
   later shows the data file sets it to 10. §5.5 is out of date.
4. **What `occlusio.lis` is for.** EDITOR_SPEC §1.3d says it belongs to
   the random map generator. RESEARCH §3, DESIGN §5.13 and MAP_FORMAT
   say it lists the squares redrawn over a unit. Not settled.
5. **Squad and vehicle limits.** GAME_MECHANICS §17 says "both sides
   together: at most 9 squads and 12 vehicles". DESIGN §4.4 shows every
   campaign map has 8–20 Chaos squads, so the limit can't count Chaos.
   GAME_MECHANICS §12 also says "up to 3 vehicles per mission".
6. **Broken links.** EDITOR_SPEC §1.1 says the SpellDef field list is in
   MODLOG; MODLOG no longer has it.
7. **Stale "unverified" marks.** EDITOR_SPEC §1.3 says which bank group
   is floors/walls/objects is unverified; DESIGN §4.1 confirmed it.
   MAP_FORMAT §2 says marker bits "seem to mirror records"; DESIGN §4.1
   checked it on all 15 maps.
8. **Stale pointers.** DESIGN §5.5 still has "Rally test: now decoded,
   see 5.10" and "Hand-to-hand: decoded, see 5.7"; FINDINGS §4.3 points
   forward to later work. These pointers can go.
9. **Two names for the editor window title.** DESIGN §2 gives "War Hammer
   40K -- Scenario Builder"; EDITOR_SPEC gives "WarHammer 40,000 Mission
   Builder". Both may exist; say so once.
10. Small: RESEARCH §4 suggests `.gitignore` = `target/`; the real file
    has `/target`. RESEARCH §6 step 1 is done.

---

## 4. The proposed files in detail

### 4.1 `AGENTS.md` (kept, small edits)

- Update the file table to the new set.
- Replace "Read this file, then `DESIGN.md`, then MODLOG" with
  "Read this file, `CLIENT.md` and the latest `MODLOG.md` entries.
  Open `RULES.md`, `DATA.md` or `ORIGINAL.md` when the task needs them."
- Add a short "how to write in these files" rule (§6 below).
- Everything else stays as it is.

### 4.2 `MODLOG.md` (unchanged)

Still the history, newest first. When the files are merged, one entry
records the move and where each old section went.

### 4.3 `CLIENT.md` (new): decisions and how the client is built

The one file besides `AGENTS.md` that an agent reads every time.

1. **Decisions** (merged from DESIGN §6.1–6.3, the MAP_FORMAT
   "Decided" notes and the FEATURES header). One list, each with date
   and "user". For example: own file formats, text and grids, converted
   data only, own save format, multiplayer postponed, Rust + Bevy 0.20,
   everything in this repo, no operating-system dialogs, old UI is
   reference only, map 1 first, data is private.
2. **Tools and versions** (from RESEARCH §1–2, §4): the crate table with
   versions, build settings. Drop the crates we decided not to use
   (`rfd`, `extol_sprite_layer`, `bevy_map_editor`) to one line.
3. **Architecture** (DESIGN §6.4), still marked "not approved" until you
   decide.
4. **Drawing the map**: the one place for the placement formula, the
   draw order inside a square, units hidden behind floors, cut-away
   levels, turning the mouse back into a square, hiding higher levels,
   the fingerprint check. Merged from EDITOR_SPEC §1.3c, §1.3d, §2.2 and
   RESEARCH §3. Function addresses stay as short evidence tags.
5. **First steps** (RESEARCH §6, step 1 marked done).
6. **Places to learn from** (RESEARCH §5 and its sources), kept short.

### 4.4 `FEATURES.md` (renamed from `.txt`): what to build, and what we don't know

- The feature list A–W stays, with its priority tags. Markdown, so
  features can be ticked off (`- [x] A1 …`).
- The header's list of decisions goes; it points to `CLIENT.md`.
- **All open questions in one place**, split three ways:
  - *For you to decide* (key list, shot timing, path preview, settings
    location, replays, opening video, macOS builds …).
  - *Rules the code has not settled* (move cost, half_turn, overwatch,
    doors, broken units Q1–Q4, psychic powers, blast radius, melta-bomb
    AP …).
  - *Data not converted yet* (colour filters, random map pieces, planet
    tables).
  Each question names the features it blocks. This replaces DESIGN §5.11
  and §6.5, FEATURES X and Y, GAME_MECHANICS §22, EDITOR_SPEC §1.5 and
  FINDINGS §6.

### 4.5 `RULES.md` (new): how the game plays

Merges `GAME_MECHANICS.txt` (manual and fan walkthrough) with DESIGN §5
(read from the program) and FINDINGS §5. Same topic order as
GAME_MECHANICS today: battlefield, turns and AP, stats, shooting,
damage, hand-to-hand, grenades, fire, morale, powers, vehicles,
equipment, units, campaign, missions, random scenarios, AI, multiplayer
(postponed).

Each rule is written **once**, as "what the client does", with a
source tag:

```
### Ranged hit chance  [CODE FUN_00446fc0; confirmed in game 2026-12-10]
1. Distance = largest of |dx|, |dy|, |dz|.
2. Out of range: 0 %. ...
Manual / walkthrough differ: the walkthrough says running is about −40;
the program and the in-game test say −30.
```

- Tags stay as now: `[CODE …]`, `[game]` (in-game test), `[M]` manual,
  `[F]` walkthrough, `[data]`, and **unverified** for guesses. Rule:
  code/data > game test > walkthrough > manual.
- **Numbers that are in `../data` are not copied.** The big weapon
  table (GAME_MECHANICS §13) and the AP and stat tables are replaced by
  "read `rules/weapons.txt`" plus a short list of where the manual and
  walkthrough disagree with the data (from DESIGN §5.12), because that
  is evidence nobody can get back from the data. Numbers that are
  *not* in the data (sustained-fire AP, ammo per volley, psychic power
  effects, the psyker success table) stay.
- Long function-address trails become one short evidence line per
  rule; the full trail moves to `ORIGINAL.md` only where it is worth
  keeping.
- The in-game test tables (hit chance 2026-12-10, cultist cover) stay:
  they are the strongest evidence we have.
- Marked **private** at the top, as GAME_MECHANICS and FINDINGS are now.

### 4.6 `DATA.md` (new): the converted data the client reads

`MAP_FORMAT.md` plus what each key *means*, which now sits in DESIGN §4.

1. Folder layout of `../data`, text syntax, goals (MAP_FORMAT §1, §3–4).
2. Terrain, objects, tilesets, art (MAP_FORMAT §5–7, §9).
3. Mission records, **one section per file** (`units.txt`,
   `triggers.txt`, `reactors.txt` …). Each one lists its keys, what each
   key means, its allowed values, and the facts checked on the 15 maps
   that the client must cope with (for example "None is written as 255
   or 65535", the three leftover links in maps 5 and 10, items past the
   end of the list). Taken from DESIGN §4.2–4.4.
4. **One table of character types** with every numbering side by side
   (map type, squad type, `random_characters.txt` group, animation group,
   armour). Replaces the five lists now spread through DESIGN.
5. Animation, shared art, sounds, video, menus, fonts (DESIGN §4.5,
   "converted to" parts).
6. How the data was made and checked (MAP_FORMAT §10).

Byte offsets appear only where a key is still `raw_XXXX`, because that
key's name *is* the offset.

### 4.7 `ORIGINAL.md` (new): the original game's files, evidence only

The archive. The client never reads these files, so nobody needs this
for daily work, but rule 5 (evidence) needs it kept.

1. Our copy and the install folder (FINDINGS §1–2, DESIGN §2–3).
2. The manual and walkthrough files and how to use them (DESIGN §2.1,
   GAME_MECHANICS header).
3. File inventory: one table merged from FINDINGS §2–3, EDITOR_SPEC §1.1
   and §1.4, and DESIGN §5.13 (each file: what it holds, its loader
   function, whether it is converted).
4. Byte layouts: map file, square, records, sprite container `.obj`,
   `.asn`, `Defs.dat`, `.idx`, sound bank (DESIGN §4.1–4.5, EDITOR_SPEC
   §1.2–1.3b). File offsets throughout.
5. Quirks of the original readers (the dropped last letter, tabs in
   `Defs.dat`, the `.asn` overflow into the next bank, USEng duplicates).

Dropped while merging: the editor's install-folder registry lookup and
folder numbers (EDITOR_SPEC §1.2), the 5-minute autosave, the editor's
view switches. These only matter for rebuilding the old editor, which
this repo doesn't do. *(Your call: they could be kept in a short
appendix instead. See §8.)*

---

## 5. Where every current section goes

| Now | Goes to |
|---|---|
| AGENTS.md | AGENTS.md (file table updated) |
| MODLOG.md | MODLOG.md |
| DESIGN §1 game at a glance | RULES §1 (merged with GAME_MECHANICS §1) |
| DESIGN §2, §2.1, §3 | ORIGINAL §1–2 |
| DESIGN §4 intro, §4.1 header, §4.2 sections table | ORIGINAL §4 |
| DESIGN §4.1 square fields (meaning) | DATA §2 (terrain) + CLIENT §4 (cut-away); byte layout to ORIGINAL |
| DESIGN §4.3 unit record | DATA `units.txt`; offsets table to ORIGINAL |
| DESIGN §4.4 other records, map checks | DATA (one section per file); offsets to ORIGINAL |
| DESIGN §4.4 "new character" (stat roll, armour, powers) | RULES (recruits, armour) + DATA character table |
| DESIGN §4.5 sound / pictures / video | DATA §5; byte layout to ORIGINAL |
| DESIGN §4.5 animation keys, vehicle parts, canisters, tokens | DATA §5 (how to pick a sequence) + CLIENT §4 (where drawn) |
| DESIGN §5 intro | RULES (merged into each topic) |
| DESIGN §5.1–5.10 | RULES, matching topic |
| DESIGN §5.11 | FEATURES open questions |
| DESIGN §5.12 | RULES (weapons: manual vs data) |
| DESIGN §5.13 | ORIGINAL §3 (loaders) + §5 (quirks); manual-vs-data AP to RULES |
| DESIGN §6.1–6.3 | CLIENT §1 |
| DESIGN §6.4 | CLIENT §3 |
| DESIGN §6.5 | FEATURES open questions |
| EDITOR_SPEC header | dropped (purpose stated once in ORIGINAL) |
| EDITOR_SPEC §1.1, §1.4 | ORIGINAL §3 |
| EDITOR_SPEC §1.2 | dropped, or appendix (§8) |
| EDITOR_SPEC §1.3, §1.3a, §1.3b | ORIGINAL §4; tile property meanings to DATA §2 |
| EDITOR_SPEC §1.3c, §1.3d | CLIENT §4 (drawing); palette and colour cycles to DATA §5 |
| EDITOR_SPEC §1.5 | FEATURES open questions |
| EDITOR_SPEC §2.1, §2.2 | CLIENT §4 (what to work out at load, cut-away rule) |
| MAP_FORMAT §1–10 | DATA §1–6 |
| FEATURES header | dropped (points to CLIENT) |
| FEATURES A–W | FEATURES.md |
| FEATURES X, Y | FEATURES open questions |
| GAME_MECHANICS header | RULES header + ORIGINAL §2 |
| GAME_MECHANICS §1–19 | RULES, matching topic |
| GAME_MECHANICS §13 weapon tables | dropped except numbers not in the data and the disagreements |
| GAME_MECHANICS §20 old UI | FEATURES §U as a short "the player needs to see/do" checklist |
| GAME_MECHANICS §21 multiplayer | RULES, last section (postponed) |
| GAME_MECHANICS §22 | FEATURES open questions (settled points into RULES) |
| FINDINGS §1–4 | ORIGINAL §1, §3, §4 |
| FINDINGS §5 | RULES (most is already repeated there) |
| FINDINGS §6–7 | answered parts: dropped; still open (v1.2 patch?) to FEATURES |
| RESEARCH §1–2, §4 | CLIENT §2 |
| RESEARCH §3 | CLIENT §4 |
| RESEARCH §5, sources | CLIENT §6 |
| RESEARCH §6 | CLIENT §5 |

---

## 6. Rules so the files stay small

Proposed for `AGENTS.md`:

1. **One fact, one place.** Before writing something down, find where it
   already lives and change it there. Elsewhere, link to it.
2. **Data numbers live in `../data`.** Don't copy values the client
   reads from the converted files; write only where other sources
   disagree with them.
3. **File offsets only**, said once per table ("offsets are file
   offsets"). Never mix in memory offsets.
4. **Settled questions leave the open list.** When a question is
   answered, write the answer where the rule lives and delete the
   question.
5. **History goes in MODLOG, not in the other files.** No "corrected
   2026-12-10", "now decoded, see …" or "earlier we guessed …" notes in
   the reference files; the reference says what is true now.

---

## 7. How the move would be done

Small steps, one MODLOG entry each, nothing deleted until its content
is in place:

1. Write `CLIENT.md` and update `AGENTS.md` (the files read every time).
2. Write `DATA.md` from MAP_FORMAT + DESIGN §4; delete `MAP_FORMAT.md`.
3. Write `ORIGINAL.md` from FINDINGS, EDITOR_SPEC and DESIGN §2–4;
   delete `FINDINGS.md` and `EDITOR_SPEC.md`.
4. Write `RULES.md` from GAME_MECHANICS + DESIGN §5; delete
   `GAME_MECHANICS.txt`.
5. Turn `FEATURES.txt` into `FEATURES.md` with the one open-question
   list; delete `DESIGN.md` and `RESEARCH.md` once nothing in them is
   left unmoved.
6. Check: search all files for old names (`DESIGN §`, `EDITOR_SPEC`,
   `GM 5` …) and fix every link; fix the code comments in `src/` that
   point to the old files.

The mistakes in §3 are fixed in the step that moves the text they're in.
Where a fix needs a check in the code or the game, it goes on the open
list instead of being guessed.

---

## 8. Decisions for you

1. **Is this split right?** In particular: should the original byte
   layouts move out into `ORIGINAL.md`, out of the files read every day?
2. **Names.** `CLIENT.md`, `RULES.md`, `DATA.md`, `ORIGINAL.md`,
   `FEATURES.md`. Or keep the old names where possible (for example keep
   `DESIGN.md` as the name of what is here called `CLIENT.md`).
3. **Old-editor details** (registry lookup, folder numbers, autosave,
   view switches): drop them, or keep a short appendix in `ORIGINAL.md`
   in case you build a map editor again?
4. **The big weapon table** from the walkthrough: drop it (the data has
   the numbers), or keep it in `RULES.md` as a quick reference?
5. **`FEATURES.txt` → `FEATURES.md`**: fine to change the format so
   features can be ticked off?
