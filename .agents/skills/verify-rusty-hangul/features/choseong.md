# Extract choseong

Choseong extraction returns the initial consonant of each Hangul syllable and leaves every non-Hangul character unchanged. The browser demo exposes this as `초성 추출`; Node exposes `Hangul#getChoseong()`.

## Sub-features

- `choseong-default` extracts choseong from the demo default `안녕하세요`.
- `choseong-mixed` keeps Latin letters, spaces, and punctuation (`Hello 안녕!` → `Hello ㅇㄴ!`).
- `choseong-node` returns the same string from the Node addon.

## How to get to it (user POV)

- Open the WASM demo and choose `초성 추출`.
- From application code: `new Hangul(text).getChoseong()` (Node) or `getChoseong(text)` after WASM `init`.

## Driving it with Playwright MCP

Preconditions:

- `control-hangul doctor` reports the expected URL and that this run owns the port.
- Demo heading is `한글 WASM 데모`.

- **Open demo.** Navigate to `control-hangul url`. Snapshot. Capture `artifacts/choseong/before.png` with heading `한글 WASM 데모` visible.
- **Default extract.** With `#inputText` still `안녕하세요`, choose the enabled button `초성 추출` and click it once. Wait until `ㅇㄴㅎㅅㅇ` appears under `결과:`. Capture `artifacts/choseong/after-default.png`.
- **Mixed script.** Fill `#inputText` with `Hello 안녕!`. Choose `초성 추출`. The result is `Hello ㅇㄴ!`. Capture `artifacts/choseong/after-mixed.png` and write that string to `artifacts/choseong/result.txt`.
- **Node entry.** Run `.agents/skills/verify-rusty-hangul/bin/control-hangul node get-choseong --text "Hello 안녕!"`. Exit code `0` and stdout `{"ok":true,"op":"get-choseong","result":"Hello ㅇㄴ!"}`.
- **Proof.** Snapshot the mixed-script after state to `artifacts/choseong/after.aria.md`. The artifacts show the heading, the input `Hello 안녕!`, and result `Hello ㅇㄴ!`.

## Gotchas

- `분해하기` and `초성 추출` overwrite the same `결과:` region. Prove choseong on a page whose last click was `초성 추출`, not a leftover disassemble string.
- Non-Hangul is copied as-is, including spaces. `Hello 안녕!` must keep the space and `!`.
- WASM initialization: same as disassemble — use an enabled button, click once, and wait for the result text rather than a fixed sleep.
- Filling the textbox without dispatching `input` leaves React on the previous string; the button will extract choseong of `안녕하세요` instead of the typed value.
