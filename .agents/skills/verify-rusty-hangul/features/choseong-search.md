# Search by choseong

Choseong search finds a consecutive run of units whose choseong (or progressive syllable prefix) matches the query. Empty query or a query longer than the target is not a match. Whitespace in the target must appear in the query. This is not in the browser demo.

## Sub-features

- `search-choseong` matches compatibility choseong (`ㅎㄱ` in `한글`).
- `search-prefix` matches a progressive syllable prefix (`한ㄱ` in `한글`).
- `search-miss` returns no match for an absent run or a whitespace skip (`한 글` vs `ㅎㄱ`).
- `search-find` returns unit and byte offsets for a hit.

## How to get to it (user POV)

- From application code: `new Hangul(text).containsChoseong(query)` / `.findChoseong(query)` (Node); WASM `containsChoseong` / `findChoseong` after `init`. There is no demo search field.

## Driving it with control-hangul

Preconditions:

- Native addon present (`bun run node:build` if `control-hangul node` says it is missing).

- **Choseong hit.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node contains-choseong --text "한글" --query "ㅎㄱ"`. Exit `0`, `result` is `true`.
- **Prefix hit.** Run `control-hangul node contains-choseong --text "한글" --query "한ㄱ"`. Exit `0`, `result` is `true`.
- **Whitespace miss.** Run `control-hangul node contains-choseong --text "한 글" --query "ㅎㄱ"`. Exit `0`, `result` is `false`.
- **Find offsets.** Run `control-hangul node find-choseong --text "안녕하세요" --query "ㅎㅅ"`. Exit `0`, `result.start` is `2` and `result.end` is `4`.
- **Empty query.** Run `control-hangul node find-choseong --text "한글" --query ""`. Exit `0`, `result` is `null`.
- **Proof.** Save commands and JSON to `artifacts/choseong-search/node-transcript.txt`. The transcript must include a `true` hit, a `false` miss, and a `find-choseong` object with `start`/`end`.

## Gotchas

- Indices are unit offsets, not UTF-16 code units. `byteStart` / `byteEnd` are UTF-8 offsets into the original string.
- `값` matches queries `가` / `갑` / `값` but not `간` (jongseong must be a prefix of the target jamo list).
- The demo cannot prove search. Choseong *extraction* (`초성 추출`) is a different feature.
