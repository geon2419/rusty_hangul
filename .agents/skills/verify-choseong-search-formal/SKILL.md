---
name: verify-choseong-search-formal
description: Exhaustively verify rusty_hangul choseong/progressive search, NFC/NFD unit parsing, unit source ranges, match UTF-8/UTF-16 code unit spans, and jamo transform/normalization output against reference semantics. Use whenever changing core Hangul parsing, jamo decomposition, choseong search, unit indexing or UTF-8/UTF-16 code unit offsets, or the to_nfc/to_conjoining_jamo/to_compatibility_jamo transforms in core/src.
allowed-tools:
  - exec
  - read
  - grep
---

# Verify choseong search formally

This skill checks one promise of the Rust core: for every bounded target/query pair in the verification domain, `find_choseong` returns exactly the first consecutive run of parsed units allowed by the documented choseong, progressive-syllable-prefix, and exact non-Hangul matching rules, with the correct unit indexes, UTF-8 code unit offsets, and UTF-16 code unit offsets; otherwise it returns `None`, and `contains_choseong` agrees. `find_choseong_all` returns every such run — including overlapping candidates — in ascending `unit_start` order, so its first element is always the `find_choseong` result and an empty result is an empty list.

In plain terms: a break can make Korean text search miss a real match, report a false match, or highlight the wrong UTF-8 or UTF-16 code units in the user's source string. UTF-8 code unit offsets that do not land on the matched units can also panic when callers slice the original string, and UTF-16 code unit offsets that split surrogate pairs break JavaScript-facing consumers.

## When to run it

Run the check before handing off any change that touches one of these files or their behavior:

| Covered file | Covered functions or behavior |
| --- | --- |
| `core/src/choseong_search.rs` | `find_choseong`, `find_choseong_all`, `match_starts`, `span_at`, `unit_matches`, `query_choseong`, `is_prefix` |
| `core/src/hangul.rs` | `Hangul::new`, `parse_char_units`, `get`, `units`, `Hangul::find_choseong`, `Hangul::find_choseong_all`, `HangulUnit::utf8_code_unit_start`, `HangulUnit::utf8_code_unit_end`, `HangulUnit::utf16_code_unit_start`, `HangulUnit::utf16_code_unit_end`, `HangulUnit::original` |
| `core/src/hangul_letter.rs` | `HangulLetter::parse`, `parse_from_char`, `disassembled_chars`, `push_disassembled_chars` |
| `core/src/choseong.rs` | choseong range checks, conjoining/compatibility mapping, `compatibility_index` |
| `core/src/jungseong.rs` | jungseong range checks and conjoining/compatibility mapping |
| `core/src/jongseong.rs` | jongseong range checks, conjoining/compatibility mapping, `decompose_complex_jongseong` |
| `core/src/nfc.rs` | modern Hangul syllable range checks |
| `core/src/nfd.rs` | NFD syllable recognition and decomposition |
| `core/src/transform.rs` | `to_nfc` (including the syllable + trailing-jongseong merge), `to_conjoining_jamo`, `to_compatibility_jamo` — verified by the transform harness below, not by the choseong harness |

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

For every pair the harness runs the real public APIs `Hangul::new`, `find_choseong`, `find_choseong_all`, and `contains_choseong`. It compares them with an independent reference implementation in the same test file. The reference `spec_find_choseong_all` collects every matching window, and the harness also checks that `find_choseong_all`'s first element equals `find_choseong` and that results are in ascending `unit_start` order. The reference parser implements the documented unit grammar: one NFC syllable is one unit; conjoining choseong + jungseong + optional jongseong is one unit; every other character is one unit. The reference matcher implements the documented query rules from `llms.txt`: syllable queries match by compatibility-jamo prefix, a lone choseong matches a syllable's initial, and non-Hangul units match only exactly. The comparison includes `unit_start`, `unit_end`, `utf8_code_unit_start`, `utf8_code_unit_end`, `utf16_code_unit_start`, and `utf16_code_unit_end`, not just existence of a match.

## Reading a failure

A real failure usually looks like this:

```text
choseong search mismatch for target "한", query "하": implementation returned None, reference semantics require Some(MatchSpans { unit_start: 0, unit_end: 1, utf8_code_unit_start: 0, utf8_code_unit_end: 3, utf16_code_unit_start: 0, utf16_code_unit_end: 1 })
```

Read the named `MatchSpans` fields as `(unit_start, unit_end, utf8_code_unit_start, utf8_code_unit_end, utf16_code_unit_start, utf16_code_unit_end)` for compactness. Here the target syllable `한` occupies unit `[0, 1)`, UTF-8 code units `[0, 3)`, and UTF-16 code units `[0, 1)`. The progressive query `하` (`ㅎㅏ`) is a jamo prefix of `한` (`ㅎㅏㄴ`), so `None` is a real search bug.

Use this distinction:

- **Real product bug:** the implementation's result contradicts the documented semantics in `llms.txt` under "Choseong search" or the NFD-unit rule near the end of that file. Report the exact target, query, actual `MatchSpans`, `Vec<MatchSpans>`, or `None`, and required `MatchSpans`, `Vec<MatchSpans>`, or `None`. Do not weaken the reference semantics to hide it.
- **Harness compile error:** treat as a broken verification harness or an API change. If the API change was intentional, update the harness call sites and this skill together.
- **Intentional semantics change:** first confirm the documentation and examples were intentionally changed. Then update the independent reference parser/matcher in `core/tests/formal_choseong_search.rs` to the new documented semantics, not by copying the implementation blindly. Extend the alphabet or bounds if the change adds a new class of input.
- **Suspicious oracle failure:** if implementation and reference disagree because the reference grammar itself misreads Unicode or the documented rules, fix the reference. Keep the failing output in the commit or handoff notes as evidence of why the oracle changed.

Never edit product code merely to make this harness pass unless the user asked for that product change. If current product code fails, report the counterexample in the code's terms.

## Transform harness

A second harness, `core/tests/formal_transform.rs`, verifies the jamo transform functions the same way — an independent reference written directly from the Unicode Hangul composition/decomposition arithmetic, never calling the product parser. Run both harnesses together:

```sh
cargo test -p rusty_hangul --test formal_choseong_search --test formal_transform -- --nocapture
```

It checks four properties:

- `to_nfc` on every string of length up to four over a ten-character alphabet (LV/LVT/compound-batchim syllables, conjoining choseong/jungseong/jongseong including a compound one, compatibility jamo, ASCII, non-BMP): greedy canonical composition, including a batchim-less precomposed syllable merging with a trailing modern conjoining jongseong (`하`+`ᆫ` → `한`). 11,111 cases.
- `to_conjoining_jamo` on every string of length up to four over an eight-character alphabet without compatibility jamo, where the internal assemble pass is the identity and decomposition must be per-syllable arithmetic. 4,681 cases.
- `to_compatibility_jamo` on the same domain: precomposed syllables AND valid conjoining clusters both decompose into compatibility jamo with compound jongseong split; lone conjoining jamo pass through unchanged. 4,681 cases.
- All 11,172 modern syllables: composition roundtrip, conjoining decomposition, compatibility-input conversion, compatibility decomposition, and the full NFC→conjoining→NFC identity roundtrip.

Reading a failure: the same drift-versus-bug discipline as the choseong harness applies. Note that `to_compatibility_jamo` deliberately decomposes valid conjoining clusters (it is documented as identical to `disassemble`, which handles NFD input) — a reference that passes conjoining clusters through unchanged is wrong, not the product. Compatibility jamo input to `to_conjoining_jamo` goes through the real `assemble`, so that conversion is verified syllable-wise rather than by reimplementing assemble policy in the reference.

Bounds: length-four strings over the listed alphabets plus the exhaustive modern-syllable sweep. Not covered: arbitrary-length inputs, archaic jamo, and the interaction of compatibility jamo sequences with the assemble policy beyond single syllables.

## Unit parsing harness

A third harness, `core/tests/formal_units.rs`, verifies unit parsing and source ranges against the documented unit grammar. Run all three:

```sh
cargo test -p rusty_hangul --test formal_choseong_search --test formal_transform --test formal_units -- --nocapture
```

It checks two properties:

- Every string of length up to four over a ten-character alphabet (LV/LVT/compound-batchim syllables, compatibility choseong, conjoining jamo, ASCII, space, non-BMP emoji): the unit structure matches the reference grammar exactly, unit originals concatenate back to the input, UTF-8 and UTF-16 ranges are contiguous and ascending, each range slices the input back to its unit source, UTF-16 ranges never split a surrogate pair (checked by `String::from_utf16` succeeding), `len()` counts units, and `get(i)` lines up with the sequence. 11,111 cases.
- All 11,172 modern syllables: each is exactly one unit spanning UTF-8 `[0, 3)` and UTF-16 `[0, 1)`.

Reading a failure: a `FromUtf16Error` panic means a UTF-16 range split a surrogate pair — that is the harm class the UTF-16 ranges exist to prevent, so treat it as a product bug in offset accounting, not a test artifact.

## Scope, bounds, and exclusions

This is exhaustive bounded verification, not a proof for every possible string. A pass covers exactly the enumerated domain above. It does not cover:

- target strings longer than four characters or query strings longer than two characters,
- Unicode characters outside the ten-character alphabet,
- every modern Hangul syllable inside this search harness,
- josa selection, jamo assembly, benchmark code, Node bindings, WASM bindings (`findChoseongAll` array shape and per-element `free()`), or the browser demo,
- performance or memory usage.

The ordinary Rust tests already include separate exhaustive checks over all modern Hangul syllables for disassembly and assemble round-tripping. Those are useful context but are not this check.

## Freshness rule

There is no hand-maintained synchronization commit. The harness is part of the normal Rust test surface, so the commit under test is the synchronization point. Do not copy a product commit hash into this document.

The machine-enforced rule is narrow: product behavior and the independent reference implementation must not drift silently. If they disagree in the enumerated domain, `cargo test -p rusty_hangul --test formal_choseong_search` fails. That failure does not prove which side is wrong; compare the implementation with the documented semantics before changing either one.

A pass also does not prove that the reference semantics matches product intent. When intentionally changing the documented rules, the owner must review and update the independent reference parser and matcher in the same change. For a regression fix or refactoring that is not meant to change the rules, do not edit the reference merely to make a failure disappear.
