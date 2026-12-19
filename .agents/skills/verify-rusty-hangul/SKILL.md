---
name: verify-rusty-hangul
description: >-
  Launch and drive rusty_hangul's browser WASM demo and published Node addon
  to prove Hangul disassemble, choseong, josa, assemble, choseong-search,
  jamo transform, and unit-inspection behavior. Use when verifying rusty_hangul, rusty hangul, the
  hangul WASM
  demo, examples/browser-basic, or when asked to prove a Hangul string-processing
  feature against the real app rather than unit tests.
---

# Verify rusty_hangul

Hangul string processing library (`core/` crate `hangul`, crates.io `rusty_hangul`) with Node (`package` `node`) and WASM (`wasm` / `hangul-wasm`) bindings. The only interactive surface is the Vite demo in `examples/browser-basic`. There is no CLI. Rust and WASM expose the same operations as Node; this skill drives the **browser demo** for disassemble/choseong and the **published Node addon** for APIs the demo does not expose.

Read `features/README.md` before a run. Drive the entry points listed in the matching feature file. Unit tests (`cargo test`, `bun test`, `node/tests/Hangul.spec.ts`) are not a substitute for this harness.

## Launch

Repo root is three directories above this skill (`rusty_hangul/`). Requires bun (`>= 1.3.3`), a Rust toolchain, `wasm-pack`, `curl`, and `lsof`. Node `>= 20` is required only for `control-hangul node`.

Default verification URL is `http://127.0.0.1:5417/` (not Vite's 5173). Isolation is port + run id:

```sh
export HANGUL_VERIFY_RUN_ID=verify-$$
export HANGUL_VERIFY_PORT=5417   # distinct port per concurrent run
.agents/skills/verify-rusty-hangul/bin/control-hangul launch
```

`launch` runs `bun install` if needed, `bun run wasm:build` when `wasm/pkg/hangul.js` or `hangul_bg.wasm` is missing (that dir is gitignored), then starts `bun run --cwd examples/browser-basic dev -- --host 127.0.0.1 --port $PORT --strictPort` in a new session via `bin/detach.py` so the demo survives the helper exiting. Ready when `GET $URL` returns the Vite document containing `id="root"`. The helper prints `url=... pid=... run_id=...`.

The demo is stateless. Two instances may share `wasm/pkg` after it is built. They must not share a port. **Refuse to drive any listener this run did not start** — including a developer's `bun run dev` on 5173.

Ready in the browser: heading `한글 WASM 데모`, textbox labelled `한글 입력:` (id `inputText`, default value `안녕하세요`), buttons `분해하기` and `초성 추출`, heading `결과:`. The buttons stay disabled until `initHangul()` resolves. Click only an enabled button, then wait for result text rather than a fixed sleep. If that first enabled click leaves `결과:` empty, treat it as a product failure.

Teardown: `control-hangul cleanup` (see Cleanup).

## Doctor

Read-only. Run after launch, after any failed drive, and whenever the instance looks off. Must pass before driving.

```sh
.agents/skills/verify-rusty-hangul/bin/control-hangul doctor
```

Pass means: the recorded PID is alive; that PID tree owns `$PORT`; `wasm/pkg/hangul.js` and `hangul_bg.wasm` exist; `GET $URL` succeeds and is the Vite demo document. Failure → do not drive. If the port is owned by another PID, stop rather than attaching.

Node-API drives also require a built native addon (`node/hangul.*.node` or `node/*.node`). `control-hangul node` checks that itself; if missing, `bun run node:build` from the repo root.

## Drive

Browser actions go through Playwright MCP (or any CDP browser) against the URL from `control-hangul url`. Node actions go through `control-hangul node`. Start from the feature map; do not skip an entry point by using a different surface and calling it verified.

**Browser handles (from `examples/browser-basic/src/App.tsx`):**

| User control | Handle |
| --- | --- |
| Page identity | role `heading` name `한글 WASM 데모` |
| Input | `#inputText` / textbox labelled `한글 입력:` |
| Disassemble | role `button` name `분해하기` |
| Choseong | role `button` name `초성 추출` |
| Output | heading `결과:` plus the following text node (no accessible name; also `.result`) |

Fill `#inputText` with Playwright fill/type so React `onChange` fires. Setting `.value` in `evaluate` without an `input` event leaves React state stale and the buttons operate on the previous string. Empty input: both buttons no-op (`if (inputText)`), so the previous result stays — that is not a new proof.

```sh
.agents/skills/verify-rusty-hangul/bin/control-hangul url
# then Playwright: navigate, snapshot, fill #inputText, click 분해하기 or 초성 추출
# wait for the button to become enabled, then for the expected result string
```

**Node (published `import { Hangul, assemble } from "node"`):**

```sh
.agents/skills/verify-rusty-hangul/bin/control-hangul node disassemble --text "안녕하세요"
.agents/skills/verify-rusty-hangul/bin/control-hangul node get-choseong --text "Hello 안녕!"
.agents/skills/verify-rusty-hangul/bin/control-hangul node josa --text "사과" --pair "을/를"
.agents/skills/verify-rusty-hangul/bin/control-hangul node josa-particle --text "사과" --pair "을/를"
.agents/skills/verify-rusty-hangul/bin/control-hangul node assemble --text "ㄱㅏㅂㅅ"
.agents/skills/verify-rusty-hangul/bin/control-hangul node assemble --text "ㄱㅏㄱㅅㅏ" --policy compound-final
.agents/skills/verify-rusty-hangul/bin/control-hangul node contains-choseong --text "한글" --query "ㅎㄱ"
.agents/skills/verify-rusty-hangul/bin/control-hangul node find-choseong --text "한글" --query "한ㄱ"
.agents/skills/verify-rusty-hangul/bin/control-hangul node find-choseong-all --text "가가가" --query "ㄱㄱ"
.agents/skills/verify-rusty-hangul/bin/control-hangul node has-batchim --text "한"
.agents/skills/verify-rusty-hangul/bin/control-hangul node disassemble-groups --text "가A값!"
.agents/skills/verify-rusty-hangul/bin/control-hangul node unit-at --text "가A값" --index 0
```

Stdout is one JSON object: `{"ok":true,"op":"...","result":...}` or `{"ok":false,"error":"..."}`. Exit code is 0 only on success.

Exact recipes live in `features/`. The demo does not expose josa, assemble, choseong search, grouped disassembly, or unit inspection — those features are Node-only in this map.

## Evidence

Proof directory (survives cleanup):

```sh
.agents/skills/verify-rusty-hangul/bin/control-hangul artifacts-dir
# → <repo>/.agents/skills/verify-rusty-hangul/artifacts/
```

Put each run under `artifacts/<feature-id>/` (see the feature files). Include:

- Browser: screenshot **before** the action (identity heading visible) and **after** (result string visible); an ARIA/accessibility snapshot of the after state; the result string itself in `result.txt`.
- Node: the exact command, stdout JSON, stderr, and exit code in `node-transcript.txt`.
- Feature id and entry point used.

Standards:

- Exercise the real user path: click the demo buttons or call the published Node export. Do not treat `cargo test` / `bun test` as proof. Do not call Rust internals.
- Capture the action and the resulting state, not only the final screen.
- WASM/Node are the production bindings. There is no mock boundary in this demo; do not stub `disassemble` / `getChoseong`.
- Record skipped or unreachable entry points as such. A Node-only proof does not verify the browser button, and the reverse is also true.

## Cleanup

```sh
.agents/skills/verify-rusty-hangul/bin/control-hangul cleanup
```

Kills only the PID tree written by `launch` (TERM, then KILL if needed), then deletes the configured state directory. Does **not** delete `artifacts/`; keep `HANGUL_VERIFY_ARTIFACTS` outside the state directory. Does not kill by process name (`vite`, `bun`). Does not remove `wasm/pkg` (build cache). After a failed iteration, run cleanup before the next launch so ports are not stranded.

## Helpers

All invocations are from the repo root. The launcher is executable:

```sh
.agents/skills/verify-rusty-hangul/bin/control-hangul launch
.agents/skills/verify-rusty-hangul/bin/control-hangul doctor
.agents/skills/verify-rusty-hangul/bin/control-hangul url
.agents/skills/verify-rusty-hangul/bin/control-hangul node <op> ...
.agents/skills/verify-rusty-hangul/bin/control-hangul artifacts-dir
.agents/skills/verify-rusty-hangul/bin/control-hangul cleanup
```

`bin/node-api.ts` is an implementation detail of `control-hangul node` (it imports `../../../../node/index.js`, the published addon). Do not invoke it with a different working-tree layout.
