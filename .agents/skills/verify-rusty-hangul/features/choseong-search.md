# Search by choseong

Choseong search finds a consecutive run of units whose choseong (or progressive syllable prefix) matches the query. Empty query or a query longer than the target is not a match. Whitespace in the target must appear in the query. A hit reports `unitStart`/`unitEnd` plus UTF-8 and UTF-16 code unit ranges in the source string. This is not in the browser demo.

## Sub-features

- `search-choseong` matches compatibility choseong (`ㅎㄱ` in `한글`).
- `search-prefix` matches a progressive syllable prefix (`한ㄱ` in `한글`).
- `search-miss` returns no match for an absent run or a whitespace skip (`한 글` vs `ㅎㄱ`).
- `search-find` returns `unitStart`/`unitEnd` and UTF-8/UTF-16 code unit source ranges for a hit.
- `search-non-bmp-range` keeps UTF-16 code unit ranges aligned with JavaScript string indexes when a non-BMP character precedes or joins the hit.
- `search-all` returns every match in ascending `unitStart` order, including overlapping hits; its first element equals `findChoseong`.

## How to get to it (user POV)

- From application code: `new Hangul(text).containsChoseong(query)` / `.findChoseong(query)` / `.findChoseongAll(query)` (Node); WASM `containsChoseong` / `findChoseong` / `findChoseongAll` after `init`. There is no demo search field.

## Driving it with control-hangul

Preconditions:

- Native addon present (`bun run node:build` if `control-hangul node` says it is missing).

- **Choseong hit.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node contains-choseong --text "한글" --query "ㅎㄱ"`. Exit `0`, `result` is `true`.
- **Prefix hit.** Run `control-hangul node contains-choseong --text "한글" --query "한ㄱ"`. Exit `0`, `result` is `true`.
- **Whitespace miss.** Run `control-hangul node contains-choseong --text "한 글" --query "ㅎㄱ"`. Exit `0`, `result` is `false`.
- **Find offsets.** Run `control-hangul node find-choseong --text "안녕하세요" --query "ㅎㅅ"`. Exit `0`; `result.unitStart` is `2`, `result.unitEnd` is `4`, `utf8CodeUnitStart`/`utf8CodeUnitEnd` are `6`/`12`, and `utf16CodeUnitStart`/`utf16CodeUnitEnd` are `2`/`4`.
- **Non-BMP range.** Run `control-hangul node find-choseong --text "🙂 한글" --query "ㅎㄱ"`. Exit `0`; `result.unitStart` is `2`, `result.unitEnd` is `4`, `utf8CodeUnitStart`/`utf8CodeUnitEnd` are `5`/`11`, and `utf16CodeUnitStart`/`utf16CodeUnitEnd` are `3`/`5`. Those UTF-16 values slice the hit with `"🙂 한글".slice(3, 5) === "한글"`. Run `control-hangul node find-choseong --text "🙂가" --query "🙂ㄱ"` too; the joined hit is UTF-8 code units `0`/`7` and UTF-16 code units `0`/`3`.
- **NFD whole-unit range.** Run `control-hangul node find-choseong --text "한" --query "하"`. Exit `0`; the progressive hit covers the whole NFD cluster (`utf8CodeUnitStart`/`utf8CodeUnitEnd` `0`/`9`, `utf16CodeUnitStart`/`utf16CodeUnitEnd` `0`/`3`), not just the leading jamo.
- **All matches.** Run `control-hangul node find-choseong-all --text "한글 공부 한국어" --query "ㅎㄱ"`. Exit `0`; `result` is a two-element array whose `unitStart` values are `0` and `6`, ordered ascending. Run `control-hangul node find-choseong-all --text "가가가" --query "ㄱㄱ"`; `result` has two overlapping hits at `unitStart` `0` and `1`. A miss (`--query "ㄱㅎ"`) returns `[]`.
- **Empty query.** Run `control-hangul node find-choseong --text "한글" --query ""`. Exit `0`, `result` is `null`.
- **Proof.** Save commands and JSON to `artifacts/choseong-search/node-transcript.txt`. The transcript must include a `true` hit, a `false` miss, and `find-choseong` objects with `unitStart`/`unitEnd`, `utf8CodeUnitStart`/`utf8CodeUnitEnd`, and `utf16CodeUnitStart`/`utf16CodeUnitEnd`, including the non-BMP case.

## Gotchas

- `unitStart` / `unitEnd` are parsed-unit indexes. `utf8CodeUnitStart` / `utf8CodeUnitEnd` are UTF-8 code unit offsets into the original string. `utf16CodeUnitStart` / `utf16CodeUnitEnd` are UTF-16 code-unit offsets suitable for JavaScript `string.slice()`.
- Progressive-prefix hits still report whole parsed units. An NFD syllable cluster is not cut in the middle even when the query matches only its leading jamo.
- `값` matches queries `가` / `갑` / `값` but not `간` (jongseong must be a prefix of the target jamo list).
- WASM `findChoseongAll` returns a JavaScript array of `ChoseongMatch` objects; each element owns WASM memory, so callers must `free()` every element when done.
- The demo cannot prove search. Choseong *extraction* (`초성 추출`) is a different feature.
