# rusty_hangul verification map

This directory is the maintained source for verifying rusty_hangul's user-facing behavior. Read this index before driving, then use the matching feature file as the recipe.

## Baseline preconditions

- Primary surface: the WASM demo at the URL printed by `control-hangul url` (default `http://127.0.0.1:5417/`).
- Secondary surface: the published Node addon via `control-hangul node` (package name `node`).
- `control-hangul doctor` must pass before any browser drive. Never drive a Vite instance this run did not start (including port 5173).
- Demo default input is `안녕하세요`. Result starts empty until a button is clicked.
- `wasm/pkg` must exist (launch builds it). Node drives need `bun run node:build` if `*.node` is missing.
- Concurrent runs set distinct `HANGUL_VERIFY_RUN_ID` and `HANGUL_VERIFY_PORT`. Shared `wasm/pkg` is fine.

## Driving conventions

- Start every recipe from the baseline unless its preconditions say otherwise.
- Browser: Playwright MCP (or CDP). Prefer the labelled textbox `#inputText` and button accessible names `분해하기` / `초성 추출`. Fill via fill/type, not a raw DOM `.value` write.
- Node: `control-hangul node` only. Treat every flag as literal.
- The demo buttons are disabled until WASM initialization finishes. After clicking an enabled button, wait for the expected result string; do not retry merely because the first result is empty.
- Restore the default input `안녕하세요` after a mutation if another feature will reuse the same page. Do not remove proof artifacts during cleanup.

## Proof and skip reporting

- Capture the user action and the resulting state, not only the final screen.
- Browser proof: before+after screenshots with heading `한글 WASM 데모` visible, an ARIA snapshot, and `result.txt`.
- Node proof: command, JSON stdout, stderr, exit code.
- Record the feature ID and entry point with every artifact.
- The demo does not expose josa, assemble, choseong search, or the transform functions. Those files list Node as the user entry point. Do not report them verified via the browser.
- Do not report a skipped entry point as verified through a different path.

## Feature entry contract

Each feature file starts with an H1 title and one paragraph describing the user-visible behavior. It then uses exactly four H2 sections in this order.

1. `Sub-features`
2. `How to get to it (user POV)`
3. `Driving it with <harness>`
4. `Gotchas`

## Features

- [Disassemble syllables](./disassemble.md) covers the demo `분해하기` button and the Node `disassemble` / `disassembleToGroups` exports.
- [Extract choseong](./choseong.md) covers the demo `초성 추출` button, mixed-script preservation, and Node `getChoseong`.
- [Select josa](./josa.md) covers Node `josa` / `josaParticle` (not in the demo).
- [Assemble jamo](./assemble.md) covers Node `assemble` and both policies (not in the demo).
- [Search by choseong](./choseong-search.md) covers Node `containsChoseong` / `findChoseong` / `findChoseongAll`, including match source ranges and overlapping matches (not in the demo).
- [Inspect Hangul units](./units.md) covers Node `length`, `get` / `HangulCharUnit` source ranges, and `hasBatchim` (not in the demo).
- [Normalize and convert jamo](./transform.md) covers Node `toNfc` / `toConjoiningJamo` / `toCompatibilityJamo` (not in the demo).
