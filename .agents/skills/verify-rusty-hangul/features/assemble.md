# Assemble jamo

Assemble joins compatibility jamo into Hangul syllables. The default policy prefers starting the next syllable when a jamo could be a compound batchim or the next choseong. `compound-final` prefers the compound batchim. Non-jamo characters pass through. This is not in the browser demo.

## Sub-features

- `assemble-default` builds a syllable under next-syllable (`ㄱㅏㅂㅅ` → `값`).
- `assemble-next` splits a following vowel (`ㄱㅏㄱㅅㅏ` → `각사`).
- `assemble-compound` keeps the compound batchim (`ㄱㅏㄱㅅㅏ` + `compound-final` → `갃ㅏ`).
- `assemble-invalid-policy` rejects an unknown policy name.

## How to get to it (user POV)

- From application code: `assemble(text)` or `assemble(text, "compound-final")` (Node); WASM `assemble` after `init`. There is no demo button.

## Driving it with control-hangul

Preconditions:

- Native addon present (`bun run node:build` if `control-hangul node` says it is missing).

- **Default policy.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node assemble --text "ㄱㅏㅂㅅ"`. Exit `0`, `result` is `값`.
- **Next syllable.** Run `control-hangul node assemble --text "ㄱㅏㄱㅅㅏ"`. Exit `0`, `result` is `각사`.
- **Compound final.** Run `control-hangul node assemble --text "ㄱㅏㄱㅅㅏ" --policy compound-final`. Exit `0`, `result` is `갃ㅏ`.
- **Invalid policy.** Run `control-hangul node assemble --text "ㄱㅏ" --policy unknown`. Exit non-zero, JSON `ok` is `false`.
- **Proof.** Save commands and JSON to `artifacts/assemble/node-transcript.txt`. The transcript must contain `값`, `각사`, and `갃ㅏ`.

## Gotchas

- Input must be compatibility jamo (`ㄱ`, `ㅏ`), not conjoining jamo.
- Omitting `--policy` is next-syllable, not compound-final. Assert the string, not the flag name.
- The demo has no assemble control. Do not treat disassemble-then-eyeball as assemble proof.
