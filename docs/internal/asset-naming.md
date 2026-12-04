# Asset naming: Korean resource paths to English

The original `data.grf` names its resources in Korean (`data/sprite/인간족/몸통/남/검사_남.spr`).
The client reads only English ASCII names (`data/sprite/human/body/male/swordman_male.spr`). The
directory tree stays the same as in RO; only the names change. `data.grf` is rebuilt by the
`grf-build` tool, which renames every entry with `ragnarok-asset-names::rename()`.

The translations live in one file: `lib/asset-names/dictionary.toml`.

## How `rename()` works

1. `\` becomes `/`, and ASCII letters become lowercase.
2. A **Hangul run** is a maximal sequence of Hangul syllables (U+AC00..U+D7A3). Each run is
   translated on its own:
   - If the whole run is a key in the dictionary, its value is used.
   - Otherwise the run is split greedily, left to right, on the longest key that matches. A
     stretch of syllables that matches no key is romanized (Revised Romanization). The pieces
     are joined with `_`.
3. ASCII characters stay as they are, except a space, which becomes `_`.
4. Any other non-ASCII character becomes `u` plus its lowercase hex code point (`u3131`).
5. No `_` is inserted between a run and the characters next to it: `_고글` becomes `_goggles`,
   `검사_남` becomes `swordman_male`, `무게50이상` becomes `weight50over`.

Examples:

| Korean path | English path |
|---|---|
| `data\sprite\인간족\몸통\남\검사_남.spr` | `data/sprite/human/body/male/swordman_male.spr` |
| `data/texture/유저인터페이스/item/빨간포션.bmp` | `data/texture/user_interface/item/red_potion.bmp` |
| `effect\니벨룽겐의 반지.wav` | `effect/nibelungen_ring.wav` |
| `data/sprite/악세사리/남/남_고글.spr` | `data/sprite/accessory/male/male_goggles.spr` |

## Dictionary format

```toml
[words]
"몬스터" = "monster"
```

- Key: Hangul syllables only (U+AC00..U+D7A3). No spaces, `_`, digits or Latin letters. A key
  is exactly one run: `"검사"`, never `"검사_남"`.
- Value: matches `^[a-z0-9]+(_[a-z0-9]+)*$`. Not empty, no leading or trailing `_`.
- Every value is unique in the file. When two keys mean the same thing, translate one more
  precisely or add a suffix: `hat` and `hat_2`.
- Keys are sorted in Unicode order.

## Translation rules

- Translate what the asset **is**, using the standard English RO names: class names as in
  iRO (`novice`, `swordman`, `knight`, `assassin_cross`), skill and status names as in iRO
  (`kyrie_eleison`, `venom_bleed`), monsters as in iRO (`poring`, `deviruchi`).
- Do not use wuxia design names here. Renaming game systems to the wuxia design is separate work.
- Short, singular, no articles (`a`, `an`, `the`).
- Possessive runs translate to the bare noun: `브라기의` is `bragi`, so `브라기의 시` becomes
  `bragi_poem`.
- Headgear (`builtin_accessory_table.rs`, the `_고글` style names) uses the iRO item name from
  the rAthena item database (`db/pre-re/item_db_equip.yml`, then `db/re/item_db_equip.yml`),
  matched by the `View` id. When a Korean name also has digits or Latin letters outside the
  run (`_RTC3등투구`), the value covers only the run (`place_helm`), so the result reads
  `_rtc3place_helm`.

## Adding or changing a word

1. Add a line under `[words]` in its sorted place.
2. Check the rules above. This script checks the file:

   ```bash
   python3 - <<'EOF'
   import re, tomllib
   from collections import Counter
   d = tomllib.load(open('lib/asset-names/dictionary.toml', 'rb'))['words']
   key = re.compile(r'^[가-힣]+$')
   val = re.compile(r'^[a-z0-9]+(_[a-z0-9]+)*$')
   assert all(key.match(k) for k in d), [k for k in d if not key.match(k)]
   assert all(val.match(v) for v in d.values()), [v for v in d.values() if not val.match(v)]
   dup = [v for v, n in Counter(d.values()).items() if n > 1]
   assert not dup, dup
   assert list(d) == sorted(d), 'keys not sorted'
   print(len(d), 'entries OK')
   EOF
   ```

3. Every Hangul run in client code must have a key (except the list below). The runs are
   listed by:

   ```bash
   export LC_ALL=C.UTF-8
   grep -rhoP '[\x{AC00}-\x{D7A3}]+' --include=*.rs lib client tools \
     --exclude=builtin_accessory_table.rs --exclude=font_atlas.rs | sort -u
   ```

4. Changing an existing value renames files. Rebuild `data.grf` with `grf-build` and update
   any literal path in code that used the old name.

### Single-syllable keys

During the greedy split, a one-syllable key matches inside any longer run that has no key of
its own. For example, an unknown run `시계` would become `poem_gye` because `시` = `poem`. Avoid
new one-syllable keys. The ones in the file are needed by paths in the code: `검 꽃 남 독 돌
떡 매 몸 별 시 여 창 책 캡 펫 햇 활`. To fix a bad split, add the longer run as its own key.

## Runs deliberately left out

These runs have no key. `rename()` romanizes them.

| Run | Where | Reason |
|---|---|---|
| `갂` | `tools/src/grf_merge/tables.rs`, doc comment | A CP949 encoding test character (`81 41`), not part of any asset name. |
| `금`, `은`, `동` | `_용투구_금/은/동` | Clearly gold, silver and bronze there, but as one-syllable keys they would break the greedy split of many other words. |
| `호` | `_고블린가면1호` .. `4호` | Counter word ("No."); one syllable, too generic. |
| `위` | `_RWC13영광의왕관1위` .. `3위` | "place" (1st place); one syllable, means "above" elsewhere. |
| `강` | `_RWC승리의왕관_8강` | "8강" = quarter-final; one syllable, means "river" or "strong" elsewhere. |
| `세` | `_랄프폰지게666세` | "the 666th"; one syllable, too generic. |
| `랄프폰지게` | `_랄프폰지게666세` | A proper name with no item in the rAthena database; spelling unknown. |

## Where names are normalized

`ragnarok_asset_names::normalize` (the same function as `rename`) is applied in one layer,
`lib/formats/src/grf.rs` and `res_name_table.rs`:

- every entry read from an archive, after EUC-KR decoding, is stored under its normalized
  key. `GrfArchive` also keeps the decoded original name (`entries_with_original_names`,
  `layered_entries_with_original_names`) for manifests;
- every lookup (`read_file`, `file_exists`, `set_override`, `remove_file`, `add_file`) and every
  `data_dir` file key is normalized the same way;
- `resnametable.txt` keys and values are normalized, so `resolve` returns English names.

So an archive that still holds Korean names opens and answers to both spellings, with no alias
table. Archives written by `create` / `add_file` always store the normalized ASCII name, and
`save()` on an archive opened with `open_rw` rewrites its names as ASCII too.

If two different original names normalize to the same key, the first entry wins, a warning is
logged, and the pair is reported by `name_collisions()` (primary archive) or
`layered_name_collisions()` (primary plus overlays). The same original name stored twice in one
archive (a patch appended to it) is not a collision: the last entry wins, as it did before
normalization.

`tools/src/grf_audit` keys and classifies entries by normalized names, including the interface
texture directories (`Category::Ui`): `user_interface` (the registry's spelling) and the older
English `userinterface`.

## Path literals in code

Every resource path or path fragment written in `lib`, `client` and `tools` is the output of
`rename()`: ASCII, lowercase, `/` as the separator, `_` instead of a space. Reading them is
the same as reading the archive. Lookups still normalize their argument, so a name that comes
from data (a Lua table, an item resource name, a name the server sends) may stay Korean and
reaches the right entry anyway.

- `lib/resources/tests/normalized_paths.rs` checks that every path the registry states is
  already normalized (`all_static_paths_are_normalized`) and pins the lookup key of every
  registry path and builder.
- The same is pinned for the headgear and identity tables (`lib/formats/tests/normalized_tables.rs`),
  for the sprite, status icon and sound tables in `lib/game`
  (`lib/game/tests/normalized_paths.rs`) and for the effect tables in `lib/effects`
  (`lib/effects/tests/normalized_paths.rs`). The snapshot files hold `normalize(path)`, so a
  literal can be rewritten in any spelling that normalizes the same way.
  To regenerate one after an intended change: `BLESS_SNAPSHOT=1 cargo test -p <crate> --test <name>`.
- The identity table (`builtin_name_table.rs`) keeps the case of its sprite names; a unit test
  pins `Poring` and `GOPINICH`. Only its Korean rows were renamed.
- When code derives something from a name, it must not read Korean characters. The mercenary
  weapon sprite word and the mercenary sex come from `normalize(name)`, so they work for the
  English built-in table and for a Korean Lua table alike.
- A new literal: write the final name. `rename("data/sprite/몬스터/poring")` gives the string to
  paste.

## English by default

Identifiers, file names and resource path literals are English ASCII. A fake resource name in a
test is English too (`red_potion`, `goblin_card`). Korean is for input that must be Korean.

Hangul syllables (U+AC00..U+D7A3) may appear in a `.rs` file under `lib/`, `client/` or `tools/`
only:

- in a file below a directory named `tests`;
- in `lib/asset-names/`;
- on a line in a `#[cfg(test)] mod … { }` module. The module ends at the first lone `}` with the
  indent of its `mod` line, as rustfmt writes it, and the scan resumes after it; with no such line
  the rest of the file is not checked. A `#[cfg(test)]` on a `use`, `fn`, `impl` or `mod x;`
  exempts nothing;
- in `tools/src/grf_merge/tables.rs`, a doc comment about CP949 bytes.

Even there, use it only where the Korean text is the point: input that stands in for original
file content (Lua tables, `resnametable.txt`, item resource names, a map list header), a chat
message, font glyphs, the tests of `ragnarok-asset-names`, `grf-build` and the lookup
normalization, and the snapshot inputs above. Name a new test that feeds original Korean data
`korean_compat_*`.

`lib/asset-names/tests/english_by_default.rs` enforces this, and that every file and directory
name under those three directories is ASCII (`target/` is skipped):

```bash
cargo test -p ragnarok-asset-names --test english_by_default
```

When it fails, replace the Korean name with the output of `ragnarok_asset_names::rename()`. A
file that really needs Hangul outside tests, such as one with player-facing text, goes into
`ALLOWLIST` in that test with its reason.

To add a new word, edit `lib/asset-names/dictionary.toml` as described in
[Adding or changing a word](#adding-or-changing-a-word).

## `grf-build`

`tools/src/bin/grf_build.rs` (logic in `tools/src/grf_build`) turns an original archive into the
archive the client reads:

```bash
cargo run -p ragnarok-tools --bin grf-build --release -- old/data.grf --out data/data.grf
```

1. Open the sources as a layered stack (first wins). Every source must open as a GRF.
2. If different original names collide, print them and exit 2 without writing anything,
   unless `--allow-collisions`.
3. Choose the entries: all of them with `--all`, otherwise everything `grf-prune` would keep
   with its default categories (`--server` and `--keep` work as in `grf-prune`).
4. Write them in name order with `GrfArchive::create` / `add_file` / `save`, renaming the
   contents of the [resource-name tables](#resource-name-tables) on the way, then the manifest
   `original<TAB>new`, sorted by `new`. The summary prints how many tables and rows changed.

The tool never modifies a source, never overwrites an existing file, and removes a partly
written output when it fails. After a rename that changes a dictionary value, run it again and
update any literal path in code that used the old name (see "Adding or changing a word").

### Resource-name tables

Some text tables hold resource names as data (`501#<name>#`). `grf-build` writes those columns
as `rename()` outputs them (`tools/src/grf_build/tables.rs`), unless `--keep-tables`. The list
is fixed and matched against the normalized entry name:

| Table | Row | Renamed |
|---|---|---|
| `data/idnum2itemresnametable.txt` | `id#name#` | `name` |
| `data/num2itemresnametable.txt` | `id#name#` | `name` |
| `data/num2cardillustnametable.txt` | `id#name#` | `name` |
| `data/resnametable.txt` | `requested#opened#` | both |
| `data/mp3nametable.txt` | `map.rsw#bgm\track.mp3#` | the track path |

- A column is decoded as CP949, renamed and written back, so a rewritten column is ASCII. The
  rest of the file stays byte for byte: comments, blank lines, text after the second `#`, line
  endings.
- A line is left alone when it is a `//` comment, when the second column is not closed by `#`,
  when a column it needs is empty, when the id is not a number, or when a column to rename is
  not valid CP949 (which includes starting with a byte order mark). A file that starts with a
  UTF-8 or UTF-16 byte order mark is left alone entirely, because the client reads it as that
  encoding.
- The track path goes through `rename()` too: `bgm\BGM01.mp3` becomes `bgm/bgm01.mp3`. A loose
  file in the client's `bgm_path` folder must have that name on a case-sensitive file system.
- Display text tables (`*displaynametable`, `*desctable`, `msgstringtable`, `skillnametable`,
  `mapnametable`) and `.lub` files are never changed: their text is for the player.

The client does not depend on this: it normalizes every lookup, so an archive built with
`--keep-tables` resolves the same resources.

Not verified here: a run on a real `data.grf`. The runtime that built this has no game assets,
so the tests use small archives written by hand.
