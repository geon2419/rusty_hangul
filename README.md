# rusty_hangul

Hangul string processing in Rust — syllable disassembly, choseong extraction, batchim/josa selection, and jamo assembly — with Node.js and WebAssembly bindings.

[한국어](./README.ko.md)

## Features

- Disassemble Hangul syllables into jamo (NFC and NFD), including grouped output
- Iterate syllables and inspect choseong / jungseong / jongseong
- Extract choseong (initial consonants), leaving non-Hangul characters as-is
- Search text by choseong or progressive syllable prefixes
- Inspect match and unit ranges as unit indexes, UTF-8 code unit offsets, and UTF-16 code unit offsets
- Detect batchim (final consonants) and select a matching josa (or the particle alone)
- Assemble jamo back into syllables

## Packages

This repository is a Cargo and bun workspace. Tagged releases are on the [Releases](https://github.com/geon2419/rusty_hangul/releases) page.

| Path | Package name | Role |
| --- | --- | --- |
| `core/` | `rusty_hangul` (imported as `hangul`) | Rust crate |
| `node/` | `node` | Node.js native addon via [napi-rs](https://napi.rs/) |
| `wasm/` | `wasm` (`hangul-wasm`) | WebAssembly bindings via wasm-bindgen |

A browser demo lives in [`examples/browser-basic`](./examples/browser-basic).

## Installation

You need a [Rust toolchain](https://rustup.rs/). Node.js and WebAssembly bindings also need [bun](https://bun.sh/) (`>= 1.3.3`). Node.js bindings require Node `>= 20`. WebAssembly builds also need [`wasm-pack`](https://rustwasm.github.io/wasm-pack/).

### Rust

The crates.io package is `rusty_hangul`. In Rust the crate is still `hangul`, so examples use `use hangul::...`. The name `hangul` is already taken on crates.io.

From crates.io:

```toml
[dependencies]
rusty_hangul = "0.3.0"
```

From a git tag:

```toml
[dependencies]
rusty_hangul = { git = "https://github.com/geon2419/rusty_hangul", tag = "v0.3.0" }
```

From a local clone, point at `core/`:

```toml
[dependencies]
rusty_hangul = { path = "path/to/rusty_hangul/core" }
```

### Node.js and WebAssembly

Clone this repository at the release tag, then build the binding you need.

```sh
git clone --branch v0.3.0 --depth 1 https://github.com/geon2419/rusty_hangul
cd rusty_hangul
bun install
bun run node:build   # native addon
# or
bun run wasm:build
```

```ts
import { Hangul, assemble, toCompatibilityJamo, toConjoiningJamo, toNfc } from "node";
```

That import works for other packages in this bun workspace. Outside the workspace, point at `./node` after a local build.

```ts
import init, { disassemble, getChoseong } from "./wasm/pkg/hangul";

await init();
```

Adjust the WASM import path to match your app. See [`examples/browser-basic`](./examples/browser-basic) for a Vite setup.

## Rust example

```rust
use hangul::{assemble, assemble_with_policy, to_compatibility_jamo, to_conjoining_jamo, to_nfc, AssemblePolicy, Hangul};

let text = Hangul::new("안녕하세요");
assert_eq!(text.disassemble(), "ㅇㅏㄴㄴㅕㅇㅎㅏㅅㅔㅇㅛ");
assert_eq!(
  text.disassemble_to_groups(),
  vec![
    vec!['ㅇ', 'ㅏ', 'ㄴ'],
    vec!['ㄴ', 'ㅕ', 'ㅇ'],
    vec!['ㅎ', 'ㅏ'],
    vec!['ㅅ', 'ㅔ'],
    vec!['ㅇ', 'ㅛ'],
  ]
);
assert_eq!(text.get_choseong(), "ㅇㄴㅎㅅㅇ");
assert!(text.contains_choseong("ㅇㄴㅎ"));
assert_eq!(text.find_choseong("ㅎㅅ").unwrap().unit_start, 2);
assert_eq!(text.find_choseong_all("ㅇ").len(), 2);
assert_eq!(text.len(), 5);
assert!(text.get(0).unwrap().is_hangul());

let mixed = Hangul::new("Hello 안녕!");
assert_eq!(mixed.get_choseong(), "Hello ㅇㄴ!");

let nfd = Hangul::new("\u{1100}\u{1161}\u{11AB}"); // 간
assert_eq!(nfd.disassemble(), "ㄱㅏㄴ");
assert_eq!(nfd.get(0).unwrap().original(), "\u{1100}\u{1161}\u{11AB}");

assert!(!Hangul::new("사과").has_batchim());
assert_eq!(Hangul::new("사과").josa("을/를").unwrap(), "사과를");
assert_eq!(Hangul::new("수박").josa("을/를").unwrap(), "수박을");
assert_eq!(Hangul::new("수박").josa("아/야").unwrap(), "수박아");
assert_eq!(Hangul::new("사과").josa_particle("을/를").unwrap(), "를");

assert_eq!(assemble("ㄱㅏㅂㅅ"), "값");
assert_eq!(
  assemble_with_policy("ㄱㅏㄱㅅㅏ", AssemblePolicy::PreferCompoundFinal),
  "갃ㅏ"
);

assert_eq!(to_nfc("\u{1112}\u{1161}\u{11AB}"), "한");
assert_eq!(to_conjoining_jamo("한"), "\u{1112}\u{1161}\u{11AB}");
assert_eq!(to_compatibility_jamo("값"), "ㄱㅏㅂㅅ");
```

## Node.js example

```typescript
import { Hangul, assemble, toCompatibilityJamo, toConjoiningJamo, toNfc } from "node";

const text = new Hangul("안녕하세요");
console.log(text.disassemble()); // "ㅇㅏㄴㄴㅕㅇㅎㅏㅅㅔㅇㅛ"
console.log(text.disassembleToGroups());
// [["ㅇ", "ㅏ", "ㄴ"], ["ㄴ", "ㅕ", "ㅇ"], ["ㅎ", "ㅏ"], ["ㅅ", "ㅔ"], ["ㅇ", "ㅛ"]]
console.log(text.getChoseong()); // "ㅇㄴㅎㅅㅇ"
console.log(text.containsChoseong("ㅇㄴㅎ")); // true
console.log(text.findChoseong("ㅎㅅ")); // { unitStart: 2, unitEnd: 4, utf8CodeUnitStart, utf8CodeUnitEnd, utf16CodeUnitStart, utf16CodeUnitEnd }
console.log(text.findChoseongAll("ㅇ").length); // 2
console.log(text.length); // 5
console.log(text.get(0)); // { original: "안", isHangul: true, ..., utf8CodeUnitStart: 0, utf8CodeUnitEnd: 3, utf16CodeUnitStart: 0, utf16CodeUnitEnd: 1 }

const mixed = new Hangul("Hello 안녕!");
console.log(mixed.getChoseong()); // "Hello ㅇㄴ!"

console.log(new Hangul("한").hasBatchim()); // true
console.log(new Hangul("사과").josa("을/를")); // "사과를"
console.log(new Hangul("수박").josa("아/야")); // "수박아"
console.log(new Hangul("사과").josaParticle("을/를")); // "를"

console.log(assemble("ㄱㅏㅂㅅ")); // "값"
console.log(toNfc("\u1112\u1161\u11AB")); // "한"
console.log(toConjoiningJamo("한")); // "한"
console.log(toCompatibilityJamo("한")); // "ㅎㅏㄴ"
console.log(assemble("ㄱㅏㄱㅅㅏ", "compound-final")); // "갃ㅏ"
```

`unitStart`/`unitEnd` are parsed-unit indexes. `utf8CodeUnitStart`/`utf8CodeUnitEnd` are UTF-8 code unit offsets (equivalently byte offsets). `utf16CodeUnitStart`/`utf16CodeUnitEnd` are UTF-16 code unit offsets, so they can be passed directly to JavaScript `string.slice()` for highlighting.

## WebAssembly example

WASM exposes free functions, not a `Hangul` class.

```typescript
import init, {
  assemble,
  disassemble,
  disassembleToGroups,
  getChoseong,
  hasBatchim,
  josa,
  josaParticle,
  unitAt,
  containsChoseong,
  findChoseong,
  findChoseongAll,
  toCompatibilityJamo,
  toConjoiningJamo,
  toNfc,
} from "./wasm/pkg/hangul";

await init();

console.log(disassemble("안녕하세요")); // "ㅇㅏㄴㄴㅕㅇㅎㅏㅅㅔㅇㅛ"
console.log(disassembleToGroups("값")); // [["ㄱ", "ㅏ", "ㅂ", "ㅅ"]]
console.log(getChoseong("Hello 안녕!")); // "Hello ㅇㄴ!"
console.log(containsChoseong("한글", "ㅎㄱ")); // true
console.log(findChoseong("한글", "한ㄱ")); // { unitStart: 0, unitEnd: 2, ... }
console.log(findChoseongAll("한글 한글", "ㅎㄱ").length); // 2 — free() each element when done
console.log(hasBatchim("한")); // true
console.log(josa("사과", "을/를")); // "사과를"
console.log(josaParticle("사과", "을/를")); // "를"
console.log(unitAt("가A", 1)); // { original: "A", isHangul: false, ... }
console.log(assemble("ㄱㅏㅂㅅ")); // "값"
console.log(toNfc("\u1112\u1161\u11AB")); // "한"
console.log(toConjoiningJamo("값")); // "값"
```

## Benchmarks

Both harnesses read the same inputs from [`benchmark/fixtures`](./benchmark/fixtures), so the Rust, Node.js, WebAssembly, and es-hangul numbers describe identical work.

| Command | What it measures |
| --- | --- |
| `cargo bench -p rusty_hangul_benchmark` | Rust core, via [criterion](https://github.com/bheisler/criterion.rs) |
| `bun run bench` | es-hangul, the Node.js binding, and the WebAssembly binding, via `vitest bench` |
| `bun run bench:report` | both harnesses at once, merged into a single table |

`bun run bench:report` builds `wasm/pkg` and the Node.js addon when they are missing, so a fresh checkout only needs Rust, bun, and [`wasm-pack`](https://rustwasm.github.io/wasm-pack/).

Benchmark names read `작업 · 입력` (what it does · what it runs on). Mean throughput in operations per second on an Apple silicon laptop (macOS arm64): read the numbers as orders of magnitude, not as precise scores.

| Benchmark | core | node | wasm | es-hangul |
| --- | ---: | ---: | ---: | ---: |
| 글자 분해 + 초성 추출 · 이름 (3자) | 2.76M | 629.3K | 1.05M | 1.37M |
| 글자 분해 + 초성 추출 · 문장 (42자) | 393.2K | 230.7K | 254.4K | 150.0K |
| 글자 분해 + 초성 추출 · 문단 (176자, 4줄) | 145.1K | 75.3K | 74.1K | 36.0K |
| 글자 분해 + 초성 추출 · 긴 문단 (407자, 9줄) | 70.2K | 34.4K | 32.2K | 15.8K |
| 글자 분해 + 초성 추출 · 한영·숫자 혼합 (41자) | 577.8K | 324.2K | 526.9K | 296.9K |
| 글자 분해 + 초성 추출 · 자모로 풀린 텍스트 (14자) | 1.35M | 448.8K | 579.7K | 693.7K |
| 초성·중성·종성 분해 · 이름 (3자) | 4.03M | 431.5K | 614.1K | 5.77M |
| 초성·중성·종성 분해 · 문장 (42자) | 324.5K | 69.5K | 66.4K | 583.5K |
| 초성·중성·종성 분해 · 문단 (176자, 4줄) | 83.5K | 13.0K | 15.7K | 132.8K |
| 받침 확인 · 이름 (3자) | 17.56M | 1.39M | 5.83M | 29.57M |
| 받침 확인 · 문장 (42자) | 833.6K | 679.8K | 1.64M | 26.94M |
| 조사 선택 (을/를) · 이름 (3자) | 13.67M | 808.9K | 2.38M | 16.22M |
| 자모 조합 · 자모 입력 (5자) | 14.37M | 4.68M | 3.70M | 249.5K |
| 초성 포함 확인 · 문장 (42자) | 739.6K | 552.5K | 1.32M | - |
| 초성 포함 확인 · 문단 (176자, 4줄) | 415.6K | 209.2K | 431.3K | - |
| 초성 위치 찾기 · 문장 (42자) | 683.7K | 406.7K | 833.5K | - |
| 초성 위치 찾기 · 문단 (176자, 4줄) | 407.4K | 226.7K | 435.7K | - |
| 초성 전체 매치 찾기 · 문장 (42자) | 564.7K | 358.2K | 803.2K | - |
| 초성 전체 매치 찾기 · 문단 (176자, 4줄) | 308.8K | 186.8K | 269.8K | - |
| 완성형으로 합성 (NFC) · 자모로 풀린 텍스트 (14자) | 2.28M | 1.52M | 1.45M | - |
| 완성형으로 합성 (NFC) · 문장 (42자) | 658.3K | 464.0K | 787.2K | - |
| 조합형 자모로 변환 · 문장 (42자) | 566.0K | 349.3K | 492.1K | - |
| 조합형 자모로 변환 · 문단 (176자, 4줄) | 280.5K | 76.2K | 139.8K | - |
| 호환 자모로 변환 · 문장 (42자) | 405.8K | 246.4K | 380.8K | - |
| 호환 자모로 변환 · 문단 (176자, 4줄) | 151.0K | 94.9K | 105.1K | - |


<details>
<summary>Benchmark → API</summary>

| Benchmark | API |
| --- | --- |
| 글자 분해 + 초성 추출 | `disassemble` + `getChoseong` |
| 초성·중성·종성 분해 | `disassembleToGroups` |
| 받침 확인 | `hasBatchim` |
| 조사 선택 (을/를) | `josa("을/를")` |
| 자모 조합 | `assemble` |
| 초성 포함 확인 | `containsChoseong("ㄷㅎ")` |
| 초성 위치 찾기 | `findChoseong("ㄴㄹ")` |
| 초성 전체 매치 찾기 | `findChoseongAll("ㄴㄹ")` |
| 완성형으로 합성 (NFC) | `toNfc` |
| 조합형 자모로 변환 | `toConjoiningJamo` |
| 호환 자모로 변환 | `toCompatibilityJamo` |

</details>

- es-hangul wins on very short inputs because it never crosses the FFI boundary; the gap reverses as input grows.
- The WebAssembly lane copies strings in and out of linear memory, so it trails the Node.js lane on long inputs even though both wrap the same Rust core.
- es-hangul has no choseong search or jamo transform API, so 초성 포함 확인, 초성 위치 찾기, 초성 전체 매치 찾기, 완성형으로 합성 (NFC), 조합형 자모로 변환, and 호환 자모로 변환 compare only the Rust lanes.
- Each row times the whole call, including the wrapper the bindings create around the input.

The `benchmark` GitHub Actions workflow runs the report on manual dispatch only and uploads `benchmark-report.json` as an artifact.

## For AI coding agents

See [`llms.txt`](./llms.txt) for a short API overview.

## License

[MIT](./LICENSE)
