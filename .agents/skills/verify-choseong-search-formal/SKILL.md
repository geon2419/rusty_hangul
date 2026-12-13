---
name: verify-choseong-search-formal
description: Exhaustively verify rusty_hangul choseong/progressive search, NFC/NFD unit parsing, and match byte spans against reference semantics. Use whenever changing core Hangul parsing, jamo decomposition, choseong search, or unit/byte offsets in core/src.
allowed-tools:
  - exec
  - read
  - grep
---

# Verify choseong search formally

This skill checks one promise of the Rust core: for every bounded target/query pair in the verification domain, `find_choseong` returns exactly the first consecutive run of parsed units allowed by the documented choseong, progressive-syllable-prefix, and exact non-Hangul matching rules, with the correct unit indexes and UTF-8 byte offsets; otherwise it returns `None`, and `contains_choseong` agrees.

In plain terms: a break can make Korean text search miss a real match, report a false match, or highlight the wrong bytes in the user's source string. Byte offsets that do not land on the matched units can also panic when callers slice the original string.

## When to run it

Run the check before handing off any change that touches one of these files or their behavior:

| Covered file | Covered functions or behavior |
| --- | --- |
| `core/src/choseong_search.rs` | `find_choseong`, `unit_matches`, `query_choseong`, `is_prefix` |
| `core/src/hangul.rs` | `Hangul::new`, `parse_char_units`, `get`, `units`, `HangulUnit::byte_start`, `HangulUnit::byte_end`, `HangulUnit::original` |
| `core/src/hangul_letter.rs` | `HangulLetter::parse`, `parse_from_char`, `disassembled_chars`, `push_disassembled_chars` |
| `core/src/choseong.rs` | choseong range checks, conjoining/compatibility mapping, `compatibility_index` |
| `core/src/jungseong.rs` | jungseong range checks and conjoining/compatibility mapping |
| `core/src/jongseong.rs` | jongseong range checks, conjoining/compatibility mapping, `decompose_complex_jongseong` |
| `core/src/nfc.rs` | modern Hangul syllable range checks |
| `core/src/nfd.rs` | NFD syllable recognition and decomposition |

Also run it when a change outside these files can alter any of those behaviors. Do not run it as a substitute for the normal test suite; it is an additional exhaustive check.

## Run

From the repository root:

```sh
cargo test -p rusty_hangul --test formal_choseong_search -- --nocapture
```

Expected result on the current code:

```text
verified 1233321 target/query cases: target len <= 4 chars, query len <= 2 chars over a 10-character NFC/NFD/jamo/non-Hangul alphabet
test exhaustive_bounded_choseong_search_matches_reference_semantics ... ok
```

The measured run time after compilation is about 3 seconds on this machine. The check uses only the Rust standard library plus the local `hangul` crate. It was established with `rustc 1.97.1 (8bab26f4f 2026-07-14)` and `cargo 1.97.1 (c980f4866 2026-06-30)` on `stable-aarch64-apple-darwin`; use the repository's normal Rust toolchain, and record a toolchain difference if a result appears toolchain-dependent.

## What is being verified

The harness is `core/tests/formal_choseong_search.rs`. It exhaustively enumerates:

- target strings of zero through four characters,
- query strings of zero through two characters,
- over this alphabet: `한`, `하`, `값`, `갑`, `ㅎ`, `ᄒ`, `ᅡ`, `ᆫ`, `A`, `🙂`.

That alphabet deliberately includes NFC syllables with and without batchim, a compound batchim syllable, a progressive-prefix syllable, compatibility choseong, conjoining NFD choseong/jungseong/jongseong, ASCII, and a four-byte non-Hangul character. The run checks 1,233,321 target/query pairs.

For every pair the harness runs the real public APIs `Hangul::new`, `find_choseong`, and `contains_choseong`. It compares them with an independent reference implementation in the same test file. The reference parser implements the documented unit grammar: one NFC syllable is one unit; conjoining choseong + jungseong + optional jongseong is one unit; every other character is one unit. The reference matcher implements the documented query rules from `llms.txt`: syllable queries match by compatibility-jamo prefix, a lone choseong matches a syllable's initial, and non-Hangul units match only exactly. The comparison includes `start`, `end`, `byte_start`, and `byte_end`, not just existence of a match.

## Reading a failure

A real failure usually looks like this:

```text
choseong search mismatch for target "한", query "하": implementation returned None, reference semantics require Some((0, 1, 0, 3))
```

Read the tuple as `(start, end, byte_start, byte_end)`. Here the target syllable `한` occupies unit `[0, 1)` and bytes `[0, 3)`. The progressive query `하` (`ㅎㅏ`) is a jamo prefix of `한` (`ㅎㅏㄴ`), so `None` is a real search bug.

Use this distinction:

- **Real product bug:** the implementation's result contradicts the documented semantics in `llms.txt` under "Choseong search" or the NFD-unit rule near the end of that file. Report the exact target, query, actual tuple or `None`, and required tuple or `None`. Do not weaken the reference semantics to hide it.
- **Harness compile error:** treat as a broken verification harness or an API change. If the API change was intentional, update the harness call sites and this skill together.
- **Intentional semantics change:** first confirm the documentation and examples were intentionally changed. Then update the independent reference parser/matcher in `core/tests/formal_choseong_search.rs` to the new documented semantics, not by copying the implementation blindly. Extend the alphabet or bounds if the change adds a new class of input.
- **Suspicious oracle failure:** if implementation and reference disagree because the reference grammar itself misreads Unicode or the documented rules, fix the reference. Keep the failing output in the commit or handoff notes as evidence of why the oracle changed.

Never edit product code merely to make this harness pass unless the user asked for that product change. If current product code fails, report the counterexample in the code's terms.

## Scope, bounds, and exclusions

This is exhaustive bounded verification, not a proof for every possible string. A pass covers exactly the enumerated domain above. It does not cover:

- target strings longer than four characters or query strings longer than two characters,
- Unicode characters outside the ten-character alphabet,
- every modern Hangul syllable inside this search harness,
- josa selection, jamo assembly, benchmark code, Node bindings, WASM bindings, or the browser demo,
- performance or memory usage.

The ordinary Rust tests already include separate exhaustive checks over all modern Hangul syllables for disassembly and assemble round-tripping. Those are useful context but are not this check.

## Coverage and synchronization record

Verification last confirmed against product code at commit:

```text
d705b09d51c333ac1506a2594f71672c017016f9
```

At that commit the check passes with the exact 1,233,321-case count shown above. The product files it describes are the files in the coverage table. The verification harness and this skill do not alter product behavior.

When any covered product file changes after that commit, treat this verification as stale until you have:

1. read the changed implementation and the reference harness side by side,
2. confirmed that the reference grammar and matcher still describe the intended documented semantics,
3. run the command in this skill,
4. updated the harness for intentional semantic changes and proved the updated harness can still fail on a representative broken variant, and
5. only then replaced the commit above with the new product-code commit.

Do not move the synchronization commit forward merely because the command passes; first confirm the verification still describes the code at that commit.
