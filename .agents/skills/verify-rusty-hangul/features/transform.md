# Normalize and convert jamo

Three free functions transform Hangul syllables between representations. `toNfc` composes conjoining jamo clusters into complete syllables (`한` → `한`). `toConjoiningJamo` expresses syllables as conjoining jamo (`한` → `한`) and also converts compatibility jamo input (`ㅎㅏㄴ` → `한`). `toCompatibilityJamo` expresses syllables as compatibility jamo (`한` → `ㅎㅏㄴ`) with compound jongseong split. Non-Hangul text and invalid clusters pass through unchanged. This is not general Unicode normalization and it is not in the browser demo.

## Sub-features

- `to-nfc-compose` joins a conjoining cluster (`한` → `한`).
- `to-nfc-syllable-jongseong` composes a batchim-less syllable with a trailing conjoining jongseong (`하`+`ᆫ` → `한`) but never overcomposes (`한`+`ᆫ` stays split).
- `to-nfc-mixed` handles mixed input (`한한a` → `한한a`) and leaves compatibility jamo alone (`ㅎㅏㄴ` unchanged).
- `to-conjoining-decompose` splits a syllable (`한` → `한`) keeping compound jongseong as one codepoint (`값` → `값`).
- `to-conjoining-compat` converts compatibility jamo input (`ㅎㅏㄴ` → `한`).
- `to-compat-decompose` splits a syllable with compound jongseong expanded (`값` → `ㄱㅏㅂㅅ`).
- `roundtrip` holds: `toNfc(toConjoiningJamo(s))` returns `s` for NFC input.

## How to get to it (user POV)

- From application code: `toNfc(text)` / `toConjoiningJamo(text)` / `toCompatibilityJamo(text)` (Node); same camelCase free functions in WASM after `init`. There is no demo button.

## Driving it with control-hangul

Preconditions:

- Native addon present (`bun run node:build` if `control-hangul node` says it is missing).

- **NFC compose.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node to-nfc --text "한"`. Exit `0`, `result` is `한`.
- **Syllable + trailing jongseong.** Run `control-hangul node to-nfc --text "한"` (conjoining `ᆫ`). `result` is `한`. Run with `--text "한ᆫ"`: `result` is `한ᆫ` unchanged — a syllable that already has a batchim does not compose.
- **Mixed input.** Run `control-hangul node to-nfc --text "한한a"`. `result` is `한한a`. Run with `--text "ㅎㅏㄴ"`: `result` is unchanged `ㅎㅏㄴ`.
- **Conjoining decompose.** Run `control-hangul node to-conjoining-jamo --text "한"`. `result` is `한`. Run with `--text "값"`: `result` is `값` (jongseong is the single codepoint `ᆹ`).
- **Compatibility input to conjoining.** Run `control-hangul node to-conjoining-jamo --text "ㅎㅏㄴ"`. `result` is `한`.
- **Compatibility decompose.** Run `control-hangul node to-compatibility-jamo --text "값"`. `result` is `ㄱㅏㅂㅅ`.
- **Roundtrip.** Run `control-hangul node to-nfc --text "한글"` (the conjoining form of `한글`). Exit `0`, `result` is `한글` — proving `toNfc(toConjoiningJamo(s))` roundtrips NFC input.
- **Non-Hangul passthrough.** Run `control-hangul node to-nfc --text "abc🙂"`. `result` is unchanged.
- **Proof.** Save commands and JSON to `artifacts/transform/node-transcript.txt`. The transcript must contain `한`, `한`, `ㄱㅏㅂㅅ`.

## Gotchas

- `to-nfc` input is *conjoining* jamo, not compatibility jamo. `ㅎㅏㄴ` is not composed; it passes through unchanged. Do not confuse the two jamo blocks — they look similar but are different codepoints.
- Compound jongseong: conjoining output keeps `ᆹ` as one codepoint, compatibility output splits it into `ㅂㅅ`. Assert the exact string, not "looks disassembled".
- These are free functions, not `Hangul` methods, in both Node and WASM.
- The demo has no control for any of these. Do not report them verified via the browser.
