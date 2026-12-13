# Select josa

Josa selection appends the matching Korean particle for a pair such as `을/를`, using the last Hangul syllable's batchim. The particle-only call returns just the particle. Trailing punctuation stays after the inserted josa. This is not in the browser demo.

## Sub-features

- `josa-batchim` selects the batchim form (`수박` + `을/를` → `수박을`).
- `josa-open` selects the no-batchim form (`사과` + `을/를` → `사과를`).
- `josa-punctuation` inserts before trailing punctuation (`사과!` + `을/를` → `사과를!`).
- `josa-particle` returns only the particle (`사과` + `을/를` → `를`).
- `josa-invalid` rejects a string that is not a supported pair.

## How to get to it (user POV)

- From application code: `new Hangul(text).josa("을/를")` or `.josaParticle("을/를")` (Node); WASM `josa` / `josaParticle` after `init`. There is no demo button.

## Driving it with control-hangul

Preconditions:

- Native addon present (`bun run node:build` if `control-hangul node` says it is missing).
- Pair strings are the full pair, either order (`을/를` or `를/을`).

- **Open syllable.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node josa --text "사과" --pair "을/를"`. Exit `0`, `result` is `사과를`.
- **Batchim syllable.** Run `control-hangul node josa --text "수박" --pair "을/를"`. Exit `0`, `result` is `수박을`.
- **Vocative.** Run `control-hangul node josa --text "수박" --pair "아/야"`. Exit `0`, `result` is `수박아`.
- **Punctuation.** Run `control-hangul node josa --text "사과!" --pair "을/를"`. Exit `0`, `result` is `사과를!`.
- **Particle only.** Run `control-hangul node josa-particle --text "사과" --pair "을/를"`. Exit `0`, `result` is `를`.
- **Invalid pair.** Run `control-hangul node josa --text "사과" --pair "을"`. Exit non-zero, JSON `ok` is `false`.
- **Proof.** Save each command plus stdout/stderr/exit to `artifacts/josa/node-transcript.txt`. The transcript must include both `사과를` and `수박을` and the invalid-pair failure.

## Gotchas

- Passing a single particle (`을`) is an error, not a default. Either order of a supported pair is accepted.
- `으로/로` uses `로` when there is no batchim or the batchim is `ㄹ`.
- No Hangul in the string is treated as no batchim.
- The demo cannot prove this feature. A screenshot of `분해하기` is not josa proof.
