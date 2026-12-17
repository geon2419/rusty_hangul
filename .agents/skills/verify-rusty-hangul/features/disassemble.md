# Disassemble syllables

Disassemble turns each Hangul syllable into compatibility jamo (NFC and NFD both count as one unit). Non-Hangul characters pass through. The browser demo exposes this as `분해하기`; Node exposes `Hangul#disassemble()`.

## Sub-features

- `disassemble-default` runs 분해하기 on the demo's default `안녕하세요`.
- `disassemble-custom` replaces the input and disassembles a different string, including a mixed-script value.
- `disassemble-compound` disassembles a syllable with a compound batchim (`값` → `ㄱㅏㅂㅅ`).
- `disassemble-node` returns the same flat jamo string from the Node addon.
- `disassemble-groups` returns per-unit jamo arrays (`가A값!` → `[["ㄱ","ㅏ"],["A"],["ㄱ","ㅏ","ㅂ","ㅅ"],["!"]]`), Node only.

## How to get to it (user POV)

- Open the WASM demo and choose `분해하기`.
- From application code: `new Hangul(text).disassemble()` / `.disassembleToGroups()` (Node) or `disassemble(text)` / `disassembleToGroups(text)` after WASM `init`.

## Driving it with Playwright MCP

Preconditions:

- `control-hangul doctor` reports the expected URL and that this run owns the port.
- The demo heading is `한글 WASM 데모`.
- Input `#inputText` is `안녕하세요` unless a step changes it.

- **Open demo.** Navigate to `control-hangul url`. Snapshot. The heading `한글 WASM 데모` is visible and `#inputText` contains `안녕하세요`. Capture `artifacts/disassemble/before.png`.
- **Default disassemble.** Choose the enabled button named `분해하기`. Click it once. Wait until the text `ㅇㅏㄴㄴㅕㅇㅎㅏㅅㅔㅇㅛ` appears under `결과:`. Capture `artifacts/disassemble/after-default.png` and write that string to `artifacts/disassemble/result.txt`.
- **Custom input.** Fill `#inputText` with `가A값!` (Playwright fill/type, not a bare `.value` assignment). Choose `분해하기`. The result is `ㄱㅏAㄱㅏㅂㅅ!`.
- **Compound batchim.** Fill `#inputText` with `값`. Choose `분해하기`. The result is `ㄱㅏㅂㅅ`.
- **Node entry.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node disassemble --text "안녕하세요"`. Exit code `0` and stdout `{"ok":true,"op":"disassemble","result":"ㅇㅏㄴㄴㅕㅇㅎㅏㅅㅔㅇㅛ"}`.
- **Grouped disassemble.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node disassemble-groups --text "가A값!"`. Exit `0`, `result` is `[["ㄱ","ㅏ"],["A"],["ㄱ","ㅏ","ㅂ","ㅅ"],["!"]]` — one array per unit, compound batchim split. `--text "안녕하세요"` gives five single-syllable groups.
- **Proof.** Snapshot the after state to `artifacts/disassemble/after.aria.md`. The screenshot and snapshot show heading `한글 WASM 데모`, the input used, and the jamo result. Keep the Node JSON (flat and grouped) beside them if the Node entries were driven.

## Gotchas

- The buttons are disabled until WASM initialization finishes. If a click on an enabled button yields an empty `결과:` even when the input is non-empty, treat it as a product failure rather than retrying.
- Empty input makes `분해하기` a no-op; the previous result remains. That is not a new disassemble proof.
- The demo uses flat `disassemble()`, not `disassembleToGroups()`. Do not assert grouped arrays from the browser; prove them through `control-hangul node disassemble-groups`. Flattening the groups equals `disassemble()`.
- Page `<title>` is still `Vite + React + TS`. Identify the app by the `한글 WASM 데모` heading.
