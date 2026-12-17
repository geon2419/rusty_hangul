# Inspect Hangul units

`Hangul` parses text into units: one NFC syllable or one NFD jamo cluster per Hangul unit, one unit per other character. Node exposes the parsed model as `.length`, `.get(index)` returning a `HangulCharUnit` (`original`, `isHangul`, `choseong`, `jungseong`, `jongseong`), and `.hasBatchim()`. WASM exposes the same queries as `hangulLen`, `unitAt`, and `hasBatchim`. There is no demo control.

## Sub-features

- `units-length` counts parsed units (`가A값` → `3`; an NFD jamo cluster counts as one).
- `units-get` returns one unit's original slice and compatibility-jamo fields, or `null` out of range.
- `units-batchim` reports whether the last Hangul syllable has a batchim, ignoring trailing non-Hangul.

## How to get to it (user POV)

- From application code: `new Hangul(text).length`, `.get(i)`, `.hasBatchim()` (Node); `hangulLen(text)`, `unitAt(text, i)`, `hasBatchim(text)` after WASM `init`. There is no demo control.

## Driving it with control-hangul

Preconditions:

- Native addon present (`bun run node:build` if `control-hangul node` says it is missing).

- **Unit count.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node length --text "가A값"`. Exit `0`, `result` is `3`. An NFD jamo cluster is one unit: `--text "간"` also gives `1`.
- **Hangul unit.** Run `control-hangul node unit-at --text "가A값" --index 0`. Exit `0`, `result` is `{"original":"가","isHangul":true,"choseong":"ㄱ","jungseong":"ㅏ","jongseong":null}`.
- **Compound batchim field.** Run `control-hangul node unit-at --text "값" --index 0`. `result.jongseong` is `"ㅄ"` — the single compound jamo; `disassemble-groups` splits it into `ㅂ`,`ㅅ`.
- **Non-Hangul unit.** Run `control-hangul node unit-at --text "가A값" --index 1`. `result` has `isHangul` `false`, null jamo fields, and `original` `A`.
- **Out of range.** Run `control-hangul node unit-at --text "가A값" --index 3`. Exit `0`, `result` is `null`. `--index -1` exits non-zero.
- **NFD unit.** Run `control-hangul node unit-at --text "간" --index 0`. `result.original` is the three-jamo cluster and `isHangul` is `true`.
- **Batchim present.** Run `control-hangul node has-batchim --text "값!"`. Exit `0`, `result` is `true` — trailing punctuation is ignored.
- **Batchim absent.** Run `control-hangul node has-batchim --text "한 가"`. Exit `0`, `result` is `false` — the last Hangul syllable is `가`. `--text "Hello"` is also `false`.
- **Proof.** Save commands and JSON to `artifacts/units/node-transcript.txt`. The transcript must include a count, a unit object, a `null`, a `true`, and a `false`.

## Gotchas

- Unit indexes are not byte or UTF-16 offsets — they match `find-choseong`'s `start`/`end`. NFC syllable or NFD jamo cluster = one unit; every other character = one unit.
- `choseong`/`jungseong`/`jongseong` are compatibility-jamo strings, `null` on non-Hangul units and for an absent `jongseong`. A compound batchim reports the compound char (`ㅄ`), not the split pair.
- `original` is the source slice for that unit; NFD units keep their conjoining jamo.
- `hasBatchim` inspects the last Hangul syllable only: `"값!"` is `true`; `"한 가"` and `"Hello"` are `false`.
- WASM names differ (`hangulLen`, `unitAt`, `hasBatchim`); the demo cannot prove any of this.
