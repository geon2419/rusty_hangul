//! Exhaustive bounded verification of the jamo transform functions against
//! independent reference semantics written directly from the Unicode Hangul
//! composition/decomposition rules. Nothing here calls the product parser:
//! the reference scans chars and applies arithmetic composition itself.

use hangul::{to_compatibility_jamo, to_conjoining_jamo, to_nfc};

const HANGUL_BASE: u32 = 0xAC00;
const HANGUL_LAST: u32 = 0xD7A3;
const N_COUNT: u32 = 21 * 28;
const T_COUNT: u32 = 28;
const CONJOINING_CHOSEONG_BASE: u32 = 0x1100;
const CONJOINING_CHOSEONG_LAST: u32 = 0x1112;
const CONJOINING_JUNGSEONG_BASE: u32 = 0x1161;
const CONJOINING_JUNGSEONG_LAST: u32 = 0x1175;
const CONJOINING_JONGSEONG_BASE: u32 = 0x11A8;
const CONJOINING_JONGSEONG_LAST: u32 = 0x11C2;
const CONJOINING_JONGSEONG_INDEX_BASE: u32 = 0x11A7;

const COMPAT_JONGSEONG_SPLIT: [&str; 28] = [
  "", "ㄱ", "ㄲ", "ㄱㅅ", "ㄴ", "ㄴㅈ", "ㄴㅎ", "ㄷ", "ㄹ", "ㄹㄱ", "ㄹㅁ", "ㄹㅂ", "ㄹㅅ", "ㄹㅌ",
  "ㄹㅍ", "ㄹㅎ", "ㅁ", "ㅂ", "ㅂㅅ", "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅊ", "ㅋ", "ㅌ", "ㅍ", "ㅎ",
];

fn is_conjoining_choseong(ch: char) -> bool {
  (CONJOINING_CHOSEONG_BASE..=CONJOINING_CHOSEONG_LAST).contains(&(ch as u32))
}

fn is_conjoining_jungseong(ch: char) -> bool {
  (CONJOINING_JUNGSEONG_BASE..=CONJOINING_JUNGSEONG_LAST).contains(&(ch as u32))
}

fn is_conjoining_jongseong(ch: char) -> bool {
  (CONJOINING_JONGSEONG_BASE..=CONJOINING_JONGSEONG_LAST).contains(&(ch as u32))
}

/// Precomposed syllable without a batchim (LV form), per Unicode arithmetic.
fn lv_syllable_parts(ch: char) -> Option<(u32, u32)> {
  let code = ch as u32;
  if !(HANGUL_BASE..=HANGUL_LAST).contains(&code) || (code - HANGUL_BASE) % T_COUNT != 0 {
    return None;
  }
  let index = code - HANGUL_BASE;
  Some((index / N_COUNT, (index % N_COUNT) / T_COUNT))
}

fn compose(choseong_index: u32, jungseong_index: u32, jongseong_index: u32) -> char {
  char::from_u32(HANGUL_BASE + (choseong_index * 21 + jungseong_index) * 28 + jongseong_index)
    .expect("valid syllable arithmetic")
}

/// Reference `to_nfc`: greedy left-to-right canonical Hangul composition.
///
/// - conjoining choseong + jungseong (+ optional modern jongseong) compose,
/// - a precomposed LV syllable + a modern conjoining jongseong compose,
/// - everything else passes through byte for byte.
fn spec_to_nfc(text: &str) -> String {
  let chars: Vec<char> = text.chars().collect();
  let mut result = String::with_capacity(text.len());
  let mut index = 0;

  while index < chars.len() {
    let ch = chars[index];

    if is_conjoining_choseong(ch)
      && chars
        .get(index + 1)
        .is_some_and(|next| is_conjoining_jungseong(*next))
    {
      let choseong_index = ch as u32 - CONJOINING_CHOSEONG_BASE;
      let jungseong_index = chars[index + 1] as u32 - CONJOINING_JUNGSEONG_BASE;
      let mut consumed = 2;
      let mut jongseong_index = 0;
      if chars
        .get(index + 2)
        .is_some_and(|next| is_conjoining_jongseong(*next))
      {
        jongseong_index = chars[index + 2] as u32 - CONJOINING_JONGSEONG_INDEX_BASE;
        consumed = 3;
      }
      result.push(compose(choseong_index, jungseong_index, jongseong_index));
      index += consumed;
      continue;
    }

    if let Some((choseong_index, jungseong_index)) = lv_syllable_parts(ch) {
      if chars
        .get(index + 1)
        .is_some_and(|next| is_conjoining_jongseong(*next))
      {
        let jongseong_index = chars[index + 1] as u32 - CONJOINING_JONGSEONG_INDEX_BASE;
        result.push(compose(choseong_index, jungseong_index, jongseong_index));
        index += 2;
        continue;
      }
    }

    result.push(ch);
    index += 1;
  }

  result
}

/// Per-character canonical decomposition of one precomposed syllable into
/// conjoining jamo. Compound jongseong stay single conjoining codepoints.
fn spec_decompose_conjoining(ch: char) -> Option<String> {
  let code = ch as u32;
  if !(HANGUL_BASE..=HANGUL_LAST).contains(&code) {
    return None;
  }
  let index = code - HANGUL_BASE;
  let mut out = String::new();
  out.push(char::from_u32(CONJOINING_CHOSEONG_BASE + index / N_COUNT).unwrap());
  out.push(char::from_u32(CONJOINING_JUNGSEONG_BASE + (index % N_COUNT) / T_COUNT).unwrap());
  let jongseong_index = index % T_COUNT;
  if jongseong_index != 0 {
    out.push(char::from_u32(CONJOINING_JONGSEONG_INDEX_BASE + jongseong_index).unwrap());
  }
  Some(out)
}

/// Reference `to_conjoining_jamo` for inputs without compatibility jamo, where
/// the internal assemble pass is the identity: decompose each precomposed
/// syllable independently, pass everything else through unchanged.
fn spec_to_conjoining_jamo_without_compat(text: &str) -> String {
  let mut out = String::with_capacity(text.len());
  for ch in text.chars() {
    match spec_decompose_conjoining(ch) {
      Some(decomposed) => out.push_str(&decomposed),
      None => out.push(ch),
    }
  }
  out
}

/// Reference `to_compatibility_jamo`: per-syllable arithmetic decomposition
/// with compound jongseong split into individual compatibility jamo.
fn spec_decompose_compatibility(ch: char) -> Option<String> {
  let code = ch as u32;
  if !(HANGUL_BASE..=HANGUL_LAST).contains(&code) {
    return None;
  }
  let index = code - HANGUL_BASE;
  Some(spec_decompose_cluster_compatibility(
    (index / N_COUNT) as usize,
    ((index % N_COUNT) / T_COUNT) as usize,
    (index % T_COUNT) as usize,
  ))
}

/// Reference decomposition of a conjoining jamo cluster into compatibility
/// jamo. Indexes are the same Unicode ordering the syllable arithmetic uses,
/// so the compat tables apply directly; compound jongseong split.
fn spec_decompose_cluster_compatibility(
  choseong_index: usize,
  jungseong_index: usize,
  jongseong_index: usize,
) -> String {
  const CHOSEONG_COMPAT: [u32; 19] = [
    0x3131, 0x3132, 0x3134, 0x3137, 0x3138, 0x3139, 0x3141, 0x3142, 0x3143, 0x3145, 0x3146, 0x3147,
    0x3148, 0x3149, 0x314A, 0x314B, 0x314C, 0x314D, 0x314E,
  ];
  let mut out = String::new();
  out.push(char::from_u32(CHOSEONG_COMPAT[choseong_index]).unwrap());
  out.push(char::from_u32(0x314F + jungseong_index as u32).unwrap());
  out.push_str(COMPAT_JONGSEONG_SPLIT[jongseong_index]);
  out
}

/// Reference `to_compatibility_jamo`, matching the documented `disassemble`
/// semantics: precomposed syllables AND valid conjoining clusters both
/// decompose into compatibility jamo, while lone conjoining jamo and every
/// other character pass through unchanged.
fn spec_to_compatibility_jamo(text: &str) -> String {
  let chars: Vec<char> = text.chars().collect();
  let mut out = String::with_capacity(text.len());
  let mut index = 0;

  while index < chars.len() {
    let ch = chars[index];

    if is_conjoining_choseong(ch)
      && chars
        .get(index + 1)
        .is_some_and(|next| is_conjoining_jungseong(*next))
    {
      let choseong_index = (ch as u32 - CONJOINING_CHOSEONG_BASE) as usize;
      let jungseong_index = (chars[index + 1] as u32 - CONJOINING_JUNGSEONG_BASE) as usize;
      let mut consumed = 2;
      let mut jongseong_index = 0usize;
      if chars
        .get(index + 2)
        .is_some_and(|next| is_conjoining_jongseong(*next))
      {
        jongseong_index = (chars[index + 2] as u32 - CONJOINING_JONGSEONG_INDEX_BASE) as usize;
        consumed = 3;
      }
      out.push_str(&spec_decompose_cluster_compatibility(
        choseong_index,
        jungseong_index,
        jongseong_index,
      ));
      index += consumed;
      continue;
    }

    match spec_decompose_compatibility(ch) {
      Some(decomposed) => out.push_str(&decomposed),
      None => out.push(ch),
    }
    index += 1;
  }

  out
}

fn enumerate_strings(alphabet: &[char], max_len: usize) -> Vec<String> {
  let mut result = vec![String::new()];
  let mut current = vec![String::new()];
  for _ in 0..max_len {
    let mut next = Vec::new();
    for prefix in &current {
      for ch in alphabet {
        let mut candidate = prefix.clone();
        candidate.push(*ch);
        next.push(candidate);
      }
    }
    result.extend(next.iter().cloned());
    current = next;
  }
  result
}

#[test]
fn exhaustive_bounded_to_nfc_matches_reference_semantics() {
  // 하(LV) 한(LVT) 값(compound batchim) + conjoining 한ᆹ + compat ㅎ + ASCII + non-BMP
  let alphabet = [
    '하', '한', '값', '\u{1112}', '\u{1161}', '\u{11AB}', '\u{11B9}', 'ㅎ', 'A', '🙂',
  ];
  let mut cases = 0usize;
  for target in enumerate_strings(&alphabet, 4) {
    let actual = to_nfc(&target);
    let expected = spec_to_nfc(&target);
    assert_eq!(
      actual, expected,
      "to_nfc mismatch for {target:?}: implementation returned {actual:?}, reference requires {expected:?}"
    );
    cases += 1;
  }
  println!("verified {cases} to_nfc cases: len <= 4 over a 10-character mixed alphabet");
}

#[test]
fn exhaustive_bounded_to_conjoining_jamo_matches_reference_semantics() {
  // No compatibility jamo in this alphabet: the internal assemble pass is the
  // identity there, so decomposition must be purely per-syllable arithmetic.
  let alphabet = [
    '한', '하', '값', '\u{1112}', '\u{1161}', '\u{11AB}', 'A', '🙂',
  ];
  let mut cases = 0usize;
  for target in enumerate_strings(&alphabet, 4) {
    let actual = to_conjoining_jamo(&target);
    let expected = spec_to_conjoining_jamo_without_compat(&target);
    assert_eq!(
      actual, expected,
      "to_conjoining_jamo mismatch for {target:?}: implementation returned {actual:?}, reference requires {expected:?}"
    );
    cases += 1;
  }
  println!("verified {cases} to_conjoining_jamo cases: len <= 4 over an 8-character alphabet without compatibility jamo");
}

#[test]
fn exhaustive_bounded_to_compatibility_jamo_matches_reference_semantics() {
  let alphabet = [
    '한', '하', '값', '\u{1112}', '\u{1161}', '\u{11AB}', 'A', '🙂',
  ];
  let mut cases = 0usize;
  for target in enumerate_strings(&alphabet, 4) {
    let actual = to_compatibility_jamo(&target);
    let expected = spec_to_compatibility_jamo(&target);
    assert_eq!(
      actual, expected,
      "to_compatibility_jamo mismatch for {target:?}: implementation returned {actual:?}, reference requires {expected:?}"
    );
    cases += 1;
  }
  println!("verified {cases} to_compatibility_jamo cases: len <= 4 over an 8-character alphabet");
}

#[test]
fn exhaustive_all_modern_syllables_transform_roundtrips() {
  let mut cases = 0usize;
  for index in 0..(19 * 21 * 28) {
    let syllable = char::from_u32(HANGUL_BASE + index).unwrap();
    let text = syllable.to_string();

    let conjoining = spec_decompose_conjoining(syllable).unwrap();

    // composition roundtrip: conjoining form composes back to the syllable
    assert_eq!(
      to_nfc(&conjoining),
      text,
      "to_nfc failed to compose the conjoining form of {syllable:?}"
    );

    // decomposition matches arithmetic
    assert_eq!(
      to_conjoining_jamo(&text),
      conjoining,
      "to_conjoining_jamo mismatch for {syllable:?}"
    );

    // compatibility-jamo input converts to the same conjoining output
    let compat = spec_decompose_compatibility(syllable).unwrap();
    assert_eq!(
      to_conjoining_jamo(&compat),
      conjoining,
      "to_conjoining_jamo compat-input mismatch for {syllable:?} (compat {compat:?})"
    );

    // compatibility decomposition matches arithmetic
    assert_eq!(
      to_compatibility_jamo(&text),
      compat,
      "to_compatibility_jamo mismatch for {syllable:?}"
    );

    // full roundtrip NFC -> conjoining -> NFC is the identity
    assert_eq!(
      to_nfc(&to_conjoining_jamo(&text)),
      text,
      "roundtrip broke for {syllable:?}"
    );

    cases += 1;
  }
  println!("verified {cases} modern syllables: composition, decomposition, compat-input conversion, roundtrips");
}
