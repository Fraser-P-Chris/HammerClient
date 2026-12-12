# EDITOR_SPEC.md: how the original loads and draws maps

This started as the specification for a new map editor, read from the
original Scenario Builder (`WH40K_TD.exe`). It is **not the
specification for the client**, but the first steps of the editor and
the client are the same: load a map and draw it. The client draws from
the converted data in `../data` (`MAP_FORMAT.md`), so the file layouts
here are background; what matters for the client is how the art is
placed (§1.3c), the drawing order (§1.3d) and what the game works out
from the map (Part 2).

Notes:
- Written in our own words, no decompiled code. Every claim gives its
  evidence; **[unverified]** marks guesses.
- "A new editor" below means the map editor this was written for. Where
  it says what a new editor must write, the client only needs to read.

Status: Part 1 (files and drawing) written 2026-12-10; Part 2 (what
the game works out from the map) 2026-12-10.

Note: the editor's own window title is "WarHammer 40,000 Mission
Builder" (UTF-16 resource string at 0x8F8A62). "Scenario Builder" and
"Mission Builder" mean the same program.

---

## Part 1. Files the editor reads and writes

### 1.1 First inventory (from file names inside WH40K_TD.exe)

Source: a string search of the scratch copy of WH40K_TD.exe (sha256
88eba30d…). A name in the program does not prove the editor uses that
file. Rows marked confirmed have their open/read/write function traced.
"Seen at" is the string's address.

**Map files (read and write)**

| File | Seen at | Use | Status |
|---|---|---|---|
| `Maps\*.MAP` (gzip, `WHMAP` v8) | DESIGN §4.1–4.4 | The map itself | Layout decoded. Save/load FUN_0041e490 / FUN_0041e5e0 |
| `ChapterNN.TXT` next to the map | DESIGN §4.4 | Mission text, written when saving | Decoded |
| `Maps\temp.map` | 0x4C47D4 | Autosave every 5 minutes | Confirmed from code (§1.4) |

**Art and how it is drawn (read)**

| File | Seen at | Use | Status |
|---|---|---|---|
| `Sets\<name>.set` | `.set` 0x4BFEB0 | Which art banks a map uses | Confirmed from code (§1.3) |
| `Obj\%s.obj` | 0x4BFDFC | Sprite banks (tiles, walls, objects) | Container format partly known (FINDINGS §4.3) |
| `Assign\%s.asn` | 0x4BFE04 | Frame rules per bank | Text; meaning partly known |
| `Obj\*.rec` | not found as a string | Companion to `.obj` | **[unverified]** |
| `Man_Shadow.obj`, `can.obj`, `token.obj`, `specials.obj`; `hill.obj`, `grass.obj` | 0x4BFEB8–0x4C30A4 | Fixed art banks | First four: load order confirmed (§1.3); what each shows **[unverified]**; `hill`/`grass` not traced |
| `cursors.spr` | 0x4C3080 | Editor cursors | Interface only, so probably not needed |
| `Pic\WH40K.PCX` | 0x4BFB94 + `.PCX` | **The palette** (its last 768 bytes) | Confirmed from code (§1.3c) |
| `WH40K.PAL` | 0x4C2C1C + 0x4C78DC | Marker file that locates the install (§1.2) | Confirmed from code |
| `Data\Cycle.cyc` | 0x4C47B0 | Colour cycling | Confirmed from code (§1.3c) |
| `Ambush.pal` | 0x4C2D5C | None found: no code uses the string | — |
| `Filters\wh40k.flt` | 0x4BFB9D, messages 0x4CA1EC–0x4CA4C0 | Colour filter tables (lighting/tint). Has a header, a filter count and named filters | Format not decoded |
| `Misc\occlusio.lis` | 0x4BFC04 | Which neighbouring tiles are redrawn over a unit | Text; meaning partly known |
| `GDestroy.dat` | 0x4C17A0 | "Generic destroy" table: what objects turn into when destroyed. Sections GENERIC_DESTROY_OBJECT_FILES / GENERIC_DESTROY_TABLE | Not decoded |
| Unit animation `Anim\WarHammer.ani` + `Idx\WarHammer.idx` | `WarHammer` 0x4C47C8, `\WARHAMMER\` 0x4C2C30 | Unit sprites shown on the map | **[unverified]** whether the editor draws units with them |

**Game data the editor reads**

| File | Seen at | Use | Status |
|---|---|---|---|
| `Data\Defs.dat` (name from the `.set` file) | "ReadInMasterDefs" 0x4C0450 | Tile properties per art frame | Confirmed from code (§1.3) |
| `WeapDef.dat` | WeapDef.cpp 0x4C53DC; "Too many Weapon Defs" 0x4C18CC | Weapons for unit equipment | Format known (FINDINGS §3) |
| `VehicDef.dat` | 0x4C0B58 | Vehicles | Known |
| `SpellDef.dat` | 0x4C0B40 | Psychic powers for psykers | Field list in MODLOG (2026-12-10) |
| `RandChar.dat` | 0x4C311C, checks 0x4C3128 / 0x4C3154 | Stats for new units by type and level | Known |
| `GenericData.dat` | 0x4C34CC | Core rules | Known |
| `Random_AI.dat` | 0x4C34EC | AI types for units | Known (data) |
| `encyclopedia.dta` | 0x4BFA98 | Encyclopedia text | Probably not needed |
| `keymap.dta` | 0x4C1CB8 | Key bindings | Interface only |

**Random maps (read)**

The editor includes the random map generator.

| File | Seen at | Use |
|---|---|---|
| `RandomMaps\Raid\`, `HeadHunter\`, `SandD\`, `Assult\` `*.SMF` | 0x4C32C0–0x4C3301 | Map pieces per mission type |
| `RandomMaps\RandomList.dat` | 0x4C33B8 | List of pieces |
| `RandomMaps\RndCharLev.dat`, `RndCharStats.dat` | 0x4C3418, 0x4C3460 | Random unit levels and stats |

**Menus, sounds and other files** (probably not needed for the new
editor; listed for completeness)

| File | Seen at | Use |
|---|---|---|
| `*.mnu` (ChaEquip, UltEquip, Ultra_/Chaos_Psyker, encyclopedia, randomMap) | 0x4BD108–0x4BD6BC | Game-style menus the editor reuses for equipment, psykers and random maps |
| `WH40K.DS`, `%s%d%c.wav` | 0x4C47BC, 0x4C3A8C | Sounds (reactors name sound files, DESIGN §4.4) |
| `ScreenShot%d.PCX` | 0x4C4268 | Screenshots, written by the editor |

### 1.2 How the editor builds file paths (from code)

Every game file is found by one path helper, FUN_0046a880. It takes a
file name and a folder number, and builds
`<install folder>\<folder name>\<file name>`. Then it checks that the
file exists; if not, it reports "Not Found". The install folder is held
in a buffer at 0x4C2C30 (its default text is `\WARHAMMER\`).

**Where the install folder comes from (from code, FUN_004673f0).** At
start-up the editor reads the registry value `PALFILE` under
`HKEY_LOCAL_MACHINE\Software\RandomGames\WH40K_TD\1.0`. It holds the
full path of the file `WH40K.PAL`; the folder part of that path becomes
the install folder. If the value is missing, the editor looks for
`WH40K.pal` itself (FUN_0046a100) and writes the value back. So
`WH40K.PAL` (1 byte) is only a marker that says "the game is here". A
new editor can simply ask the user for the install folder.

The folder names come from strings at 0x4C8090–0x4C8144:

| No. | Folder | No. | Folder | No. | Folder |
|---|---|---|---|---|---|
| 1 | `Obj` | 0x0B | `Cursor` | 0x14, 0x17 | `Flic` |
| 3 | `Data` | 0x0C | `Assign` | 0x15 | `Idx` |
| 4 | `Spr` | 0x0D | `Sets` | 0x16 | `Midi` |
| 5 | `Buttons` | 0x0E | `Misc` | 0x18 | `Vals` |
| 6 | `Anim` | 0x0F | `Msn_G` | 0x19 | `Filters` |
| 7 | `Pic` | 0x10 | `Custom_G` | 0x1A | `Smk` |
| 8 | `Maps` | 0x11 | `Save_G` | 0x1B | install folder itself |
| 9 | `Wav` | 0x12 | `Fonts` | 0x1C | `Single_G` |
| 0x0A | `Menu` | 0x13 | `Sounds` | | |

Some of these folders don't exist in the GOG install (`Spr`, `Buttons`,
`Flic`, `Midi`, `Vals`, `Msn_G`, `Custom_G`, `Single_G`); they are
probably left over from development **[unverified]**. The new editor
only needs `Obj`, `Data`, `Assign`, `Sets`, `Misc`, `Maps`, `Filters`,
and the install folder itself.

Text data files are opened with the C library's file-open function
(FUN_004ad88b) in text mode and read one line at a time by FUN_0049af50,
which skips blank lines (inferred: the blank lines in `map01.set` are
skipped). Lines end in CR LF.

Low-level binary access goes through FUN_00469b70 / FUN_00469bd0, which
open a file with Windows' CreateFileA. Their callers are the colour
filter reader (`FltrRead.c` messages, FUN_00482bb0 …) and FUN_00466390.

### 1.3 Confirmed so far: loading a map's art (from code)

**FUN_0041d890** ("EngineIO.c: ReadInMissionFlcs") loads everything a
map's tile set needs. It is given the set name stored in the map header
(DESIGN §4, header 0x034). If that set is already loaded it does nothing.
Otherwise, in this order:

1. Loads two fixed art banks: `Obj\specials.obj` and `Obj\Man_Shadow.obj`.
2. Opens `Sets\<set name>.set` and reads it line by line:
   - line 1: the set's title, e.g. "Map 01, Jungles and Temple" (ignored
     by the loader);
   - line 2: the tile-definition file name without extension, e.g.
     `Defs` → `Data\Defs.dat`, read by **FUN_004239b0**
     ("ReadInMasterDefs");
   - line 3: four counts `a b c d`, e.g. `11 13 15 51`. The four groups
     are kept as start offsets (a, a+b, a+b+c). The total is the number
     of bank names that follow (FINDINGS: floors, left walls, right
     walls, objects **[unverified which is which]**);
   - then one bank name per line, at most 8 characters (longer names
     are an error). For each name `N` at position *i*, it loads
     `Obj\N.obj` (the pictures) and `Assign\N.asn` (frame rules, kept in
     a 0x600-byte table per bank, see §1.3b). The bank number used by the map is
     *i*.
3. Fills unused bank-name slots up to 400 with a default name.
4. Loads two more fixed banks after the set's own: `Obj\can.obj` (bank
   number = total) and `Obj\token.obj` (total + 1). `can` is very
   likely the canister art **[unverified]**.
5. For each object file listed in `GDestroy.dat`, loads
   `Assign\<name>.asn` and `Obj\<name>.obj` ("Could not find Generic
   Destroy … File" if missing).

Checked against the install: `Sets\map01.set` has exactly this shape
(title, `Defs`, blank, `11 13 15 51`, blank, then bank names).

**FUN_004239b0** reads `Data\Defs.dat` into a table of 12-byte entries,
one per tile. Keywords and what they set:

| Keyword | Effect (bits in the 12-byte entry) |
|---|---|
| `EDIT n` | Starts entry *n*; sets bits 0x3C of byte 3 |
| `ICON` | byte 0 bit 0x02 |
| `TRANSPARENT` | byte 0 bit 0x04 |
| `NOTENTERABLE` | byte 0 bit 0x01 |
| `INVERTED` | byte 0 bit 0x08 |
| `GRADIENT x…` | bits 4–7 of the first 16-bit word (slope) |
| `WINDOW` | byte 1 bit 0x02 |
| `MOVECOST n` | bits 0–3 of the 16-bit word at +2 |
| `PROTECTION n` | bits 4–9 of the word at +2 (cover) |
| `VISIBILITY n` | bits 10–13 of the word at +2 |
| `STOPMOVE sides…` | OR'd into the 32-bit value at +4 |
| `STOPSIGHT sides…` | OR'd into the 32-bit value at +8 |

**How the file is read (from code, FUN_004239b0):**

- Text, one keyword per line, read in lines of at most 80 characters.
  Keywords are matched in upper case (the file mixes `Movecost` and
  `MOVECOST`).
- Lines whose first word is not a keyword (comments starting `#`, the
  `DEFS n` line, blank lines) are skipped.
- `END` stops reading.
- `EDIT n` selects entry *n*; later keywords change that entry.
  Selecting an entry also sets its visibility to 15. Entries never
  selected stay all zero.
- Numbers are read with a plain decimal read.
- In the install's `Defs.dat`: 756 entries; 3 are `TRANSPARENT`.

**Words after `STOPMOVE` / `STOPSIGHT`** (FUN_00423df0). These name
the 27 small cells of a square: three heights (`B_` bottom, `M_`
middle, `T_` top) × nine positions (`M` centre plus eight compass
sides). Each word sets one bit; unknown words (such as `#`) are
ignored.

| Position | B_ bit | M_ bit | T_ bit |
|---|---|---|---|
| N  | 0x1   | 0x200   | 0x40000   |
| NE | 0x2   | 0x400   | 0x80000   |
| E  | 0x4   | 0x800   | 0x100000  |
| NW | 0x8   | 0x1000  | 0x200000  |
| M  | 0x10  | 0x2000  | 0x400000  |
| SE | 0x20  | 0x4000  | 0x800000  |
| W  | 0x40  | 0x8000  | 0x1000000 |
| SW | 0x80  | 0x10000 | 0x2000000 |
| S  | 0x100 | 0x20000 | 0x4000000 |

So each height uses 9 bits (bottom from bit 0, middle from bit 9, top
from bit 18), in the same position order.

**Words after `GRADIENT`** (same function): `FLAT` 0, `N` 1, `NE` 2,
`E` 3, `SE` 4, `S` 5, `SW` 6, `W` 7, `NW` 8.

**Slope value used by the editor** (FUN_0041b780, for a square's
floor): −1 if the floor slot is not in use; otherwise, if `INVERTED`
is set, 9 + (bits 5–7 of the first word); else the `GRADIENT` value.
So 0 means a flat floor. **[from code]**

**From frame to entry:** the floor's bank and frame pick the `.asn`
row (§1.3b); its `DEF` number is the `Defs.dat` entry. Frames with no
`DEF` rule use entry 0 **[unverified: assumes the `.asn` table starts
empty; not read where it is cleared]**. The lookup itself is from code
(FUN_00421290, FUN_0041b780).

Keyword strings are at 0x4C03C8–0x4C0448, cell words at
0x4C0484–0x4C0544. The editor only reads this file.

### 1.3a Picture banks: `.obj` (from code, checked on 3 files)

Loader: FUN_0046d3d0 for map banks (at most 400; "Attempting to Load
to many Objects"). FUN_0046d590 does the same for "misc" banks (at most
110), such as `specials` and `Man_Shadow`. Both call the same three file
routines: open (FUN_004714a0), index (FUN_00471680) and frames
(FUN_004718a0). All numbers are little-endian. The editor only reads
these files.

**File header** (32 bytes, offset 0):

| Offset | Size | Meaning |
|---|---|---|
| 0x00 | 4 | Number of frames *n* |
| 0x04 | 4 | Offset of the frame index (always 0x20 in the files checked) |
| 0x08 | 4 | Size of the frame index in bytes (= *n* × 8) |
| 0x0C | 4 | Offset where frame data starts (*base*) |
| 0x10 | 4 | Size of the frame data (= file size − *base*) |
| 0x14 | 12 | Zero in the files checked; not used by the loader |

**Frame index:** *n* entries of 8 bytes: frame offset (from *base*) and
frame size in bytes.

**Each frame:**

| Offset | Size | Meaning |
|---|---|---|
| 0x00 | 2 | X offset from the square's anchor to the frame's left edge (signed; §1.3c) |
| 0x02 | 2 | Y offset from the square's anchor to the frame's top edge (signed; §1.3c) |
| 0x04 | 2 | Width in pixels (128 for a floor tile) |
| 0x06 | 2 | Height in pixels (63 for a floor tile) |
| 0x08 | 4 | Zero in the files checked |
| 0x0C | 2 | Size of the pixel data (= frame size − 24) |
| 0x0E | 2 | Zero in the files checked |
| 0x10 | 8 | Zero in the file; the loader fills it in memory (pointer to the pixel data, and 0) |
| 0x18 | … | Pixel data, run-length coded (§1.3c) |

Checked on `Obj\jungtil.obj` (18 frames), `specials.obj` (52) and
`can.obj` (301). In all three, the index size is *n* × 8, the pixel size
is the frame size − 24, and the last frame ends exactly at the end of the
file.


### 1.3c Drawing a frame, and where it goes (from code, checked on every frame)

**Pixel data** (decoded by FUN_00472120, the sprite drawer): the frame
has `height` rows, top to bottom. Each row is a list of codes and ends
with a `0` byte:

| Code byte | Followed by | Meaning |
|---|---|---|
| `0x00` | — | End of this row |
| `0x80` | *n* (1 byte) | Skip *n* pixels (transparent) |
| `0x01`–`0x7F` (= *n*) | colour (1 byte) | *n* pixels of that colour |
| `0x81`–`0xFF` | *n* = code − 0x80 colour bytes | Copy *n* pixels as given |

Pixels are 8-bit palette indexes. Transparency comes only from the
skip code, so no colour number means "see-through". A row may end
before the full width; the rest of that row is transparent.

**Checked:** our decoder decoded all 19,033 frames in
all 734 `Obj\*.obj` files of the install with no errors. For every
frame, no row is wider than the frame and the data fits its size field.

**Placing a frame on the map** (FUN_00418d30 draws the map; FUN_00418310
turns a square into a screen point; FUN_004183d0 applies scroll and
zoom):

    anchor_x = (a − b) × 64 − 64
    anchor_y = (a + b) × 32 − level × 48 − 32
    screen   = anchor / zoom − scroll
    frame top-left = screen + (frame X, frame Y)

*a* and *b* are the square's two grid coordinates, in the order the
code passes them (which one the map file calls "x" is still to be
matched to DESIGN §4). The grid constants are at 0x4BFB28–0x4BFB3C:
tile 128 × 64, half-tile 64 × 32, one level is 48 pixels high, zoom
divisor 1, map 130 × 100 squares.

So the frame's X/Y (§1.3a) is the offset from the square's anchor to
the frame's top-left corner. This is what puts the tree sprite on the
tree's square: the map stores *which* frame stands on *which* square,
and the frame itself says where its picture sits relative to that
square.

**Checked by drawing:** a 3 × 3 patch of `jungtil` frame 1 drawn with
these rules joins into one seamless diamond, and an object frame
(`treemac2` frame 0) lands in the middle square. The test picture is
in the private scratch folder, not in the project (game art).

**Palette (from code):** at start-up the editor's main function
FUN_004581e0 loads the picture `Pic\WH40K.PCX` (FUN_0046c630: name +
`.PCX` 0x4C8478, folder 7). The PCX reader FUN_0046bc50 takes the
**last 768 bytes of the file** as 256 colours (red, green, blue, one
byte each, full 0–255 range) and makes them the screen palette
(FUN_0046c1b0). Every sprite uses this one palette. A new editor should
read the same 768 bytes. `WH40K.pal` is *not* a palette: see §1.2.
`Ambush.pal` has no code that uses it.

**Colour cycling (from code):** right after, the editor loads
`Data\Cycle.cyc` (FUN_004682e0; it first tries a `.CCP` file). It is
text, `~` ends it, at most 10 entries of five `Name : value` lines:
start colour, end colour, active, timer, timer step. FUN_00468010 then
rotates those palette ranges over time (animated water, lights). A new
editor can ignore this, or copy it for looks.

### 1.3d Drawing a whole map: order (from code, checked by drawing)

**Which square is which.** The editor's map in memory is the same grid
as the file (DESIGN §4.1): cell (x, y, level) is at
`(x + y × 130) × 16 bytes + level × (130 × 100 × 16)`, memory 0x5CAC70.
The draw loop bounds the first number by 130 and the second by 100, so
**a = x (column), b = y (row)** in the placement formula of §1.3c.
**[from code: FUN_004193f0, FUN_00418d30, limits at 0x4BFB38/0x4BFB3C]**

**The four art slots.** Each cell starts with four 2-byte slots: floor,
left wall, right wall, object. As a 16-bit number (low byte first):

| Bits | Meaning |
|---|---|
| 0–7 | Bank number: position in the `.set` bank list, counting from 0 |
| 8–14 | Frame number in that bank |
| 15 | **Drawn**. If this bit is clear, the slot is not drawn at all |

So the top bit is the
**"in use"** switch, and **frame 0 is a real picture**, not "nothing".
Checked on `Chapter01.MAP`: 2,175 ground-level floors have the bit set
and frame 0 (bank 0, a plain ground tile), and the drawing is correct
with them.

**Slots without the bit are leftovers.** Many slots have a bank and
frame but no "in use" bit (9,772 on map 1, 44,474 on map 15). They are
not hidden art:
- In all 15 campaign maps, *every* slot whose bank number is past the
  end of the map's bank list has the bit clear (17,166 slots, no
  exception). Such slots could not be drawn at all, so they are old
  data, probably left when a map's `.set` list was changed.
- No slot with the bit set points outside its map's own `.set` banks
  (never `can`, `token` or `destroy`).

The most likely reason is that erasing in the editor clears only the
top bit **[unverified: the erase code is not read yet]**. A new editor
must write these leftover bytes back unchanged to get a byte-identical
file, and must treat them as empty.

**How the map loads (from code, FUN_0041e970).** The editor reads the
file straight into memory, with no changes: set name (0x80 bytes),
cursor state (0x50 bytes, to 0x5322A0), scroll x and y (4 + 4), the
overlay switch (1), the viewed level (2), the view switches (2), one
more 2-byte value at 0x517190 (unknown), then the whole grid
(1,456,000 bytes, to 0x5CAC70), then four 4-byte numbers: end column
(0x4BFB3C), end row (0x4BFB38), first column (0x784748), first row
(0x78474C). These four numbers are also the draw limits: squares
outside them get the filler tile.

**Order of squares.** FUN_00418d30 walks the screen from top to bottom,
so squares further back (smaller x + y) are drawn first and nearer
ones over them. Squares outside the map get bank 0 frame 0 as a filler.

**Order inside one square** (FUN_004193f0). Levels from 0 (ground) up
to the level the user is viewing; each level is 48 pixels higher.
On each level:

1. Floor, if its "drawn" bit is set, view switch 1 is on, and the
   cell's cut-away value (bits 11–13 of the 4-byte number at cell +12)
   is above the viewed level. Byte 13 is normally 0x38, which gives 7,
   so floors normally show. The editor can lay a marker from
   `specials.obj` on top (movement cost / height view, read from
   `Defs.dat` through the frame's `DEF`).
2. If the floor is in use: FUN_004191b0 redraws any character or
   vehicle standing on the same level in the square **behind-left**
   (x − 1) and **behind-right** (y − 1), clipped to this square's
   outline. Those were already drawn, but this square's floor has just
   painted over the part that sticks out, so they are put back on top.
   The square's own walls and object then go over them.
3. Left wall, right wall, object, in that order (view switch 2).
4. Editor markers from the flags at cell +12 (bits 0x1, 0x20, 0x40,
   0x100, 0x10000, 0x100000, 0x400 …), drawn with `token.obj`. These are
   triggers, reactors and similar mission markers. Which bit is which
   and which token frame the game draws for it: DESIGN §4.1 and §4.5
   (from data and WH40K.exe FUN_00457360).
5. The square's own character, if cell flag 0x4 is set (FUN_004298e0,
   view switch 4), and vehicle, if flag 0x8 is set (FUN_0042ac70, view
   switch 8). Then a few more helpers (FUN_0042b530, FUN_0042b430,
   FUN_0042b4b0) and the cursor. So flags 0x4 / 0x8 at cell +12 mean
   "a character / a vehicle stands here" **[from code]**. Flag 0x4 must
   match the character records' square lists (§2.1).

The view switches are a 16-bit word at 0x5C9C72 (1 floors, 2 walls and
objects, 4/8/0x20/0x40/0x80/0x100/0x200/0x400/0x1000 markers). They are
editor display settings. **Original editor only**: the order of
drawing matters, the switches do not.

**Checked by drawing:** our own drawing script (from this
section) drew squares 30–45 × 30–45 of `Chapter01.MAP`, all levels, with
the `map01` set: 966 sprites. Ground tiles join without gaps, trees,
plants and a walled building stand on their squares, and nearer things
cover further ones correctly. The picture is game art and stays in the
private scratch folder.

**`Misc\occlusio.lis` (from code, FUN_0041a9f0).** Text: the first line
is a count; then that many lines of three numbers `x y z`, stored at
0x53242A (6 bytes each), count at 0x532428. The error box says
"Random Games", so it belongs to the random map generator, not the
normal drawing. Its exact use is **[not yet traced]**.

### 1.3b Frame rules: `.asn` (from code, checked on all 693 files)

Reader: FUN_00424730 ("ReadInDefAssignments"). Text, one rule per line:

    first[-last]:KEYWORD value;

- `#` starts a comment line.
- `END_OF_FILE` stops reading.
- A rule covers one frame or a range of frames.

Every bank has a table of 12 bytes per frame, held in memory at
0x532640 + bank × 0x600. That is room for **128 frames per bank**.

| Keyword | Value | Stored at (in the 12 bytes) | Meaning |
|---|---|---|---|
| `DEF n` | number | +4 (16 bits) | Which `Defs.dat` entry this frame uses (move cost, cover, sight) |
| `TYPE n` | number | +8 (16 bits) | Object type **[unverified meaning]** |
| `DMG1LNK n` | number | +10 (8 bits) | Frame shown when damaged |
| `DESTROY n` | number | +11 (8 bits) | Frame shown when destroyed **[unverified]** |
| `MACROLNK n dx dy dz` | 4 numbers | +6 (16 bits) = n; +0 (32 bits) = offset packed by FUN_00418140 | Multi-square objects: "the next part of this object is frame n, at (dx, dy, dz) squares from me" |

**Multi-square objects (`MACROLNK`).** A big object, such as a large
tree, is cut into parts, one per square (and level) it covers. Each
part's frame names the next part and where it is; the last part points
back to the first, so the parts form a ring. Example shape (not quoted
from a file): frame 1 → frame 2 one square up a level, frame 2 → frame 3
one column left, …, last → frame 1.

- **Packing (FUN_00418140):** the offset is stored as one number
  `|dx| + (|dy| + (signs × 7 + |dz|) × 100) × 130`, where `signs` has
  bit 4 for negative dx, 2 for negative dy, 1 for negative dz. It gives
  −1 if any size is too big (|dx| ≥ 130, |dy| ≥ 100, |dz| ≥ 7).
  **[from code]**
- **Checked on all 15 campaign maps:** of 15,159 in-use slots holding a
  `MACROLNK` frame, 15,152 have the named next part at the named
  offset, in the same slot (floor/wall/object), same bank, in use.
- The 7 exceptions are all `stree_b` frame 31, which says "next is
  frame 1" while the maps always have frame 17 there. This looks like a
  mistake in the original `stree_b.asn`. A new editor should accept it.
- Whether the editor places or erases all parts together when the user
  places one is **[not yet read from code]**. The rebuild should do so
  to keep maps consistent.

How often each keyword is used across all 693 files: DEF 6,760,
DMG1LNK 5,914, DESTROY 4,626, MACROLNK 3,701, TYPE 1,894. Two lines
have no space after the keyword (`DESTROY13`, `DEF185`), so a reader
must not require one.

**Quirk in the original data:** `Assign\chs_hblk.asn` and `cs_hblk2.asn`
say `80-159:TYPE 42;`, but their banks have only 112 frames. The
reader does not check the range, so frames 128–159 run into the *next*
bank's table and set TYPE 42 on its frames 0–31. Whether the next
bank's own `.asn` overwrites that depends on load order. This is
"from code"; the effect in the game has not been seen. These banks
appear in `GEN_ARC`, `GEN_WAS`, `GEN_SWA`, `map04`, `map11`, `map13`
and `map14`. The new editor should copy this behaviour if it wants
identical tile properties, or clamp ranges to the bank's frame count
and report it.

### 1.4 Other files confirmed from code

| File | Function | Read/write | Notes |
|---|---|---|---|
| `Maps\temp.map` | FUN_00458a10 (editor main loop) | Write | **Autosave.** Every 300,000 ms (5 minutes) the editor saves the open map to `Maps\temp.map` with the normal map-save function FUN_0041e490, then restores the map's real file name. A new editor does not need to copy this. |
| `Misc\occlusio.lis` | FUN_0041a9f0 | Read | Count, then `x y z` lines; random-map use (§1.3d) |
| `Data\GDestroy.dat` | xref 0x42BF06 | Read | Function not decoded yet |
| `Filters\*.flt` | FUN_00482bb0, FUN_00482cc0, FUN_00482e80 | Read (the code can also write the filter count: "WriteNumFilters") | Binary; header, filter count, filters by name |
| `RandomMaps\…\*.SMF` | FUN_0043f710 and others | Read | Random-mission setup builds `…\OBJECTIVE\Assult\`, `SandD\`, `HeadHunter\` paths by mission type 1–3 |

### 1.5 Still to do for Part 1

1. Decode the `GDestroy.dat` and `.flt` readers, and what
   `occlusio.lis` is used for.
2. Which marker bit at cell +12 is which (0x4 character and 0x8
   vehicle are done), the editor's erase and place code (does it clear
   only the top bit? does it place all `MACROLNK` parts?). No `.rec` reader has
   been found yet, so the editor may not use `.rec` files
   **[unverified]**.
3. Done: install folder (§1.2), palette (§1.3c), draw order (§1.3d).
4. Check which `Data\*.dat` files the editor loads at start-up
   (WeapDef, VehicDef, SpellDef, RandChar, GenericData, StdWeap …).
5. Write the full layout of every file that is needed, or point to
   DESIGN.md §4 for those already decoded.


## Part 2. What the game works out from the map

From the map, the game takes some values as saved and works others out
again. The client works out all of them at load and keeps them up to
date (MAP_FORMAT.md goal 3).

### 2.1 What the game does with each saved value (from code, WH40K.exe)

The game reads the map body with FUN_0045c060, in the same order as the
editor (§1.3d), then runs FUN_0045be10 and the records loader
FUN_0046a630.

| Saved value | What the game does |
|---|---|
| Art slots (bank, frame, in-use bit) | Used as saved |
| Cut-away value, bits 11–13 at cell +12 | Used as saved for campaign maps; worked out again for single squares when the map changes in play (FUN_0045c610). The rule: §2.2 |
| Bit 15 (0x8000) at cell +12 | Worked out again for the whole map at mission start (FUN_0045e570, from FUN_0045c130): set when the square's left wall, right wall or object is in use and its `DEF` number is 200–699 |
| Flag 0x4 "a character is here" | Set and cleared when a character moves (FUN_0045de20, called from the movement code, e.g. FUN_0044a8c0). It always matches the squares in the characters' `covers` lists (1,954 of 1,954 flagged squares, all 15 maps) |
| Flag 0x8 "a vehicle is here" | Matches the vehicles' `covers` lists (270 squares, all 15 maps); cleared when the vehicle is removed (FUN_004aaaf0 → FUN_0045dfb0) |
| Other marker flags | Used as saved; meanings in DESIGN §4.1 |
| End/first column and row | The play limits (FUN_004a7580, which also sets the fine 3 × 3 × 3 grid limits) |
| Cursor block and view settings | Not used in play (FUN_004597d0 resets the cursor) |

A character's `covers` list: 27 entries (x in bits 16–23, y in bits
8–15, level in bits 0–7; empty = 0xFFFFFFFF), plus one more at
`alt_start`. FUN_0044a8c0 moves all of them, and their flags, when a
character moves. Most characters fill 2 squares (their own and the one
a level above); big daemons fill 27. Vehicles fill a 3 × 3 × 3 block.

The game's flag helpers are small get/set pairs at 0x45DDE0–0x45E520,
one pair per bit: 0x2, 0x4, 0x8, 0x10, 0x80, 0x100, 0x200, 0x400,
0x4000, 0x8000, 0x10000, 0x100000, 0x200000, 0x400000, 0x800000.

### 2.2 The cut-away value (from code, checked on all 15 maps)

The editor (FUN_0041fd50) and the game (FUN_0045c610) use the same
rule. It decides from which viewed level a square's floor is hidden,
because higher floors would cover it on screen. For the square (x, y,
level z):

1. Work it out only for squares inside the play limits, and only if
   the square has no floor in use or its floor is flat. Otherwise keep
   the saved value (sloped floors keep theirs).
2. Take four points just inside the square's diamond on screen: top
   (centre x, top + 2), bottom (centre x, bottom − 2), right (right − 2,
   centre y), left (left + 2, centre y).
3. Go up level by level from z + 1 to 6. A point counts as covered once
   the square under it (each level is 48 pixels higher) is inside the
   play limits and has a floor in use that is not `transparent`
   (`tiles/tile_types.txt`). A point stays covered once covered.
4. The cut-away value is the first level at which all four points are
   covered; 7 if that never happens.

Screen position (FUN_00418310): the square's 128 × 64 box has its
top-left corner at X = (x − y) × 64 − 64, Y = (x + y) × 32 − z × 48 − 32.
Finding the square under a point is the reverse; with these four points
there are no ties to round.

**Check:** with this rule, 613,005 of 613,010 squares in the play areas
of the 15 campaign maps match the saved value; 13,070 are skipped by
step 1 (sloped floors). The 5 misses are one row in chapter 5 (x 42–46,
y 48, level 0): saved 7, the rule gives 1, probably left over from an
edit **[unverified]**.
