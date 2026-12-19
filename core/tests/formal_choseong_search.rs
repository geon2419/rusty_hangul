use hangul::Hangul;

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

const COMPAT_CHOSEONG: [char; 19] = [
  'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ',
  'ㅌ', 'ㅍ', 'ㅎ',
];

const COMPAT_JUNGSEONG: [char; 21] = [
  'ㅏ', 'ㅐ', 'ㅑ', 'ㅒ', 'ㅓ', 'ㅔ', 'ㅕ', 'ㅖ', 'ㅗ', 'ㅘ', 'ㅙ', 'ㅚ', 'ㅛ', 'ㅜ', 'ㅝ', 'ㅞ',
  'ㅟ', 'ㅠ', 'ㅡ', 'ㅢ', 'ㅣ',
];

const COMPAT_JONGSEONG: [&str; 28] = [
  "", "ㄱ", "ㄲ", "ㄱㅅ", "ㄴ", "ㄴㅈ", "ㄴㅎ", "ㄷ", "ㄹ", "ㄹㄱ", "ㄹㅁ", "ㄹㅂ", "ㄹㅅ", "ㄹㅌ",
  "ㄹㅍ", "ㄹㅎ", "ㅁ", "ㅂ", "ㅂㅅ", "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅊ", "ㅋ", "ㅌ", "ㅍ", "ㅎ",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MatchSpans {
  unit_start: usize,
  unit_end: usize,
  utf8_code_unit_start: usize,
  utf8_code_unit_end: usize,
  utf16_code_unit_start: usize,
  utf16_code_unit_end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SpecUnit {
  original: String,
  utf8_code_unit_start: usize,
  utf8_code_unit_end: usize,
  utf16_code_unit_start: usize,
  utf16_code_unit_end: usize,
  jamo: Option<Vec<char>>,
}

fn syllable_jamo(
  choseong_index: usize,
  jungseong_index: usize,
  jongseong_index: usize,
) -> Vec<char> {
  let mut jamo = vec![
    COMPAT_CHOSEONG[choseong_index],
    COMPAT_JUNGSEONG[jungseong_index],
  ];
  jamo.extend(COMPAT_JONGSEONG[jongseong_index].chars());
  jamo
}

fn decompose_nfc_syllable(ch: char) -> Option<Vec<char>> {
  let code = ch as u32;
  if !(HANGUL_BASE..=HANGUL_LAST).contains(&code) {
    return None;
  }

  let index = code - HANGUL_BASE;
  Some(syllable_jamo(
    (index / N_COUNT) as usize,
    ((index % N_COUNT) / T_COUNT) as usize,
    (index % T_COUNT) as usize,
  ))
}

fn conjoining_choseong_index(ch: char) -> Option<usize> {
  let code = ch as u32;
  (CONJOINING_CHOSEONG_BASE..=CONJOINING_CHOSEONG_LAST)
    .contains(&code)
    .then(|| (code - CONJOINING_CHOSEONG_BASE) as usize)
}

fn conjoining_jungseong_index(ch: char) -> Option<usize> {
  let code = ch as u32;
  (CONJOINING_JUNGSEONG_BASE..=CONJOINING_JUNGSEONG_LAST)
    .contains(&code)
    .then(|| (code - CONJOINING_JUNGSEONG_BASE) as usize)
}

fn conjoining_jongseong_index(ch: char) -> Option<usize> {
  let code = ch as u32;
  (CONJOINING_JONGSEONG_BASE..=CONJOINING_JONGSEONG_LAST)
    .contains(&code)
    .then(|| (code - CONJOINING_JONGSEONG_INDEX_BASE) as usize)
}

fn spec_parse_units(text: &str) -> Vec<SpecUnit> {
  let chars: Vec<(usize, char)> = text.char_indices().collect();
  let mut units = Vec::new();
  let mut index = 0;
  let mut utf16_code_unit_offset = 0usize;

  while index < chars.len() {
    let (utf8_code_unit_start, ch) = chars[index];
    let utf16_code_unit_start = utf16_code_unit_offset;
    utf16_code_unit_offset += ch.len_utf16();

    if let Some(jamo) = decompose_nfc_syllable(ch) {
      let utf8_code_unit_end = utf8_code_unit_start + ch.len_utf8();
      units.push(SpecUnit {
        original: text[utf8_code_unit_start..utf8_code_unit_end].to_owned(),
        utf8_code_unit_start,
        utf8_code_unit_end,
        utf16_code_unit_start,
        utf16_code_unit_end: utf16_code_unit_offset,
        jamo: Some(jamo),
      });
      index += 1;
      continue;
    }

    if let Some(choseong_index) = conjoining_choseong_index(ch) {
      if let Some(&(jungseong_utf8_code_unit_start, jungseong_ch)) = chars.get(index + 1) {
        if let Some(jungseong_index) = conjoining_jungseong_index(jungseong_ch) {
          utf16_code_unit_offset += jungseong_ch.len_utf16();
          let mut utf8_code_unit_end = jungseong_utf8_code_unit_start + jungseong_ch.len_utf8();
          let mut consumed = 2;
          let mut jongseong_index = 0;

          if let Some(&(jongseong_utf8_code_unit_start, jongseong_ch)) = chars.get(index + 2) {
            if let Some(index_in_table) = conjoining_jongseong_index(jongseong_ch) {
              utf16_code_unit_offset += jongseong_ch.len_utf16();
              utf8_code_unit_end = jongseong_utf8_code_unit_start + jongseong_ch.len_utf8();
              consumed = 3;
              jongseong_index = index_in_table;
            }
          }

          units.push(SpecUnit {
            original: text[utf8_code_unit_start..utf8_code_unit_end].to_owned(),
            utf8_code_unit_start,
            utf8_code_unit_end,
            utf16_code_unit_start,
            utf16_code_unit_end: utf16_code_unit_offset,
            jamo: Some(syllable_jamo(
              choseong_index,
              jungseong_index,
              jongseong_index,
            )),
          });
          index += consumed;
          continue;
        }
      }
    }

    let utf8_code_unit_end = utf8_code_unit_start + ch.len_utf8();
    units.push(SpecUnit {
      original: text[utf8_code_unit_start..utf8_code_unit_end].to_owned(),
      utf8_code_unit_start,
      utf8_code_unit_end,
      utf16_code_unit_start,
      utf16_code_unit_end: utf16_code_unit_offset,
      jamo: None,
    });
    index += 1;
  }

  units
}

fn query_choseong(text: &str) -> Option<char> {
  let mut chars = text.chars();
  let ch = chars.next()?;
  if chars.next().is_some() {
    return None;
  }

  if COMPAT_CHOSEONG.contains(&ch) {
    return Some(ch);
  }

  conjoining_choseong_index(ch).map(|index| COMPAT_CHOSEONG[index])
}

fn spec_unit_matches(query: &SpecUnit, target: &SpecUnit) -> bool {
  if let (Some(query_jamo), Some(target_jamo)) = (&query.jamo, &target.jamo) {
    return query_jamo.len() <= target_jamo.len() && target_jamo.starts_with(query_jamo);
  }

  if let Some(target_jamo) = &target.jamo {
    return query_choseong(&query.original) == Some(target_jamo[0]);
  }

  query.original == target.original
}

fn spec_find_choseong(target_units: &[SpecUnit], query_units: &[SpecUnit]) -> Option<MatchSpans> {
  if query_units.is_empty() || query_units.len() > target_units.len() {
    return None;
  }

  let query_len = query_units.len();
  for start in 0..=(target_units.len() - query_len) {
    if (0..query_len)
      .all(|offset| spec_unit_matches(&query_units[offset], &target_units[start + offset]))
    {
      return Some(MatchSpans {
        unit_start: start,
        unit_end: start + query_len,
        utf8_code_unit_start: target_units[start].utf8_code_unit_start,
        utf8_code_unit_end: target_units[start + query_len - 1].utf8_code_unit_end,
        utf16_code_unit_start: target_units[start].utf16_code_unit_start,
        utf16_code_unit_end: target_units[start + query_len - 1].utf16_code_unit_end,
      });
    }
  }

  None
}

fn spec_find_choseong_all(target_units: &[SpecUnit], query_units: &[SpecUnit]) -> Vec<MatchSpans> {
  if query_units.is_empty() || query_units.len() > target_units.len() {
    return Vec::new();
  }

  let query_len = query_units.len();
  let mut matches = Vec::new();
  for start in 0..=(target_units.len() - query_len) {
    if (0..query_len)
      .all(|offset| spec_unit_matches(&query_units[offset], &target_units[start + offset]))
    {
      matches.push(MatchSpans {
        unit_start: start,
        unit_end: start + query_len,
        utf8_code_unit_start: target_units[start].utf8_code_unit_start,
        utf8_code_unit_end: target_units[start + query_len - 1].utf8_code_unit_end,
        utf16_code_unit_start: target_units[start].utf16_code_unit_start,
        utf16_code_unit_end: target_units[start + query_len - 1].utf16_code_unit_end,
      });
    }
  }

  matches
}

fn actual_find_choseong(target: &Hangul, query: &str) -> Option<MatchSpans> {
  target.find_choseong(query).map(|found| MatchSpans {
    unit_start: found.unit_start,
    unit_end: found.unit_end,
    utf8_code_unit_start: found.utf8_code_unit_start,
    utf8_code_unit_end: found.utf8_code_unit_end,
    utf16_code_unit_start: found.utf16_code_unit_start,
    utf16_code_unit_end: found.utf16_code_unit_end,
  })
}

fn actual_find_choseong_all(target: &Hangul, query: &str) -> Vec<MatchSpans> {
  target
    .find_choseong_all(query)
    .iter()
    .map(|found| MatchSpans {
      unit_start: found.unit_start,
      unit_end: found.unit_end,
      utf8_code_unit_start: found.utf8_code_unit_start,
      utf8_code_unit_end: found.utf8_code_unit_end,
      utf16_code_unit_start: found.utf16_code_unit_start,
      utf16_code_unit_end: found.utf16_code_unit_end,
    })
    .collect()
}

fn strings_up_to(alphabet: &[char], max_chars: usize) -> Vec<String> {
  let mut strings = vec![String::new()];
  let mut current = vec![String::new()];

  for _ in 0..max_chars {
    let mut next = Vec::with_capacity(current.len() * alphabet.len());
    for prefix in &current {
      for ch in alphabet {
        let mut string = prefix.clone();
        string.push(*ch);
        next.push(string);
      }
    }
    strings.extend(next.iter().cloned());
    current = next;
  }

  strings
}

#[test]
fn exhaustive_bounded_choseong_search_matches_reference_semantics() {
  const MIXED_ALPHABET: [char; 10] = ['한', '하', '값', '갑', 'ㅎ', 'ᄒ', 'ᅡ', 'ᆫ', 'A', '🙂'];
  const MAX_TARGET_CHARS: usize = 4;
  const MAX_QUERY_CHARS: usize = 2;

  let targets = strings_up_to(&MIXED_ALPHABET, MAX_TARGET_CHARS);
  let queries = strings_up_to(&MIXED_ALPHABET, MAX_QUERY_CHARS);
  let mut cases = 0usize;

  for target_text in &targets {
    let target = Hangul::new(target_text);
    let target_units = spec_parse_units(target_text);

    for query_text in &queries {
      let query_units = spec_parse_units(query_text);
      let expected = spec_find_choseong(&target_units, &query_units);
      let actual = actual_find_choseong(&target, query_text);

      assert_eq!(
        actual,
        expected,
        "choseong search mismatch for target {target_text:?}, query {query_text:?}: implementation returned {actual:?}, reference semantics require {expected:?}"
      );
      assert_eq!(
        target.contains_choseong(query_text),
        expected.is_some(),
        "contains_choseong disagrees with the exhaustive match result for target {target_text:?}, query {query_text:?}"
      );

      let expected_all = spec_find_choseong_all(&target_units, &query_units);
      let actual_all = actual_find_choseong_all(&target, query_text);
      assert_eq!(
        actual_all,
        expected_all,
        "find_choseong_all mismatch for target {target_text:?}, query {query_text:?}: implementation returned {actual_all:?}, reference semantics require {expected_all:?}"
      );
      assert_eq!(
        actual_all.first().copied(),
        actual,
        "find_choseong_all first element disagrees with find_choseong for target {target_text:?}, query {query_text:?}"
      );
      assert!(
        actual_all
          .windows(2)
          .all(|pair| pair[0].unit_start < pair[1].unit_start),
        "find_choseong_all results are not in ascending unit_start order for target {target_text:?}, query {query_text:?}"
      );
      cases += 1;
    }
  }

  println!(
    "verified {cases} target/query cases: target len <= {MAX_TARGET_CHARS} chars, query len <= {MAX_QUERY_CHARS} chars over a 10-character NFC/NFD/jamo/non-Hangul alphabet"
  );
}
