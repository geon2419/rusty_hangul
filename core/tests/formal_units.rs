//! Exhaustive bounded verification of unit parsing and source ranges against
//! independent reference semantics. The reference parser here is written
//! directly from the documented unit grammar in llms.txt — one NFC syllable is
//! one unit, a conjoining choseong+jungseong(+jongseong) cluster is one unit,
//! every other character is one unit — and never calls the product parser.

use hangul::Hangul;

const CONJOINING_CHOSEONG_BASE: u32 = 0x1100;
const CONJOINING_CHOSEONG_LAST: u32 = 0x1112;
const CONJOINING_JUNGSEONG_BASE: u32 = 0x1161;
const CONJOINING_JUNGSEONG_LAST: u32 = 0x1175;
const CONJOINING_JONGSEONG_BASE: u32 = 0x11A8;
const CONJOINING_JONGSEONG_LAST: u32 = 0x11C2;
const HANGUL_BASE: u32 = 0xAC00;

fn is_conjoining_choseong(ch: char) -> bool {
  (CONJOINING_CHOSEONG_BASE..=CONJOINING_CHOSEONG_LAST).contains(&(ch as u32))
}

fn is_conjoining_jungseong(ch: char) -> bool {
  (CONJOINING_JUNGSEONG_BASE..=CONJOINING_JUNGSEONG_LAST).contains(&(ch as u32))
}

fn is_conjoining_jongseong(ch: char) -> bool {
  (CONJOINING_JONGSEONG_BASE..=CONJOINING_JONGSEONG_LAST).contains(&(ch as u32))
}

/// Reference parse: split the input into unit source strings per the
/// documented grammar. No offsets — those are derived from the input itself.
fn spec_parse_units(text: &str) -> Vec<String> {
  let chars: Vec<char> = text.chars().collect();
  let mut units = Vec::new();
  let mut index = 0;

  while index < chars.len() {
    let ch = chars[index];

    if is_conjoining_choseong(ch)
      && chars
        .get(index + 1)
        .is_some_and(|next| is_conjoining_jungseong(*next))
    {
      let mut unit = String::new();
      unit.push(ch);
      unit.push(chars[index + 1]);
      let mut consumed = 2;
      if chars
        .get(index + 2)
        .is_some_and(|next| is_conjoining_jongseong(*next))
      {
        unit.push(chars[index + 2]);
        consumed = 3;
      }
      units.push(unit);
      index += consumed;
      continue;
    }

    units.push(ch.to_string());
    index += 1;
  }

  units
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
fn exhaustive_bounded_unit_parsing_and_ranges_match_reference_semantics() {
  // LV/LVT/compound-batchim syllables, compat choseong, conjoining jamo,
  // ASCII, a space, and a non-BMP character that occupies two UTF-16 units.
  let alphabet = [
    '한', '하', '값', 'ㅎ', '\u{1112}', '\u{1161}', '\u{11AB}', 'A', ' ', '🙂',
  ];
  let mut cases = 0usize;

  for target in enumerate_strings(&alphabet, 4) {
    let parsed = Hangul::new(&target);
    let units: Vec<_> = parsed.units().collect();
    let spec_units = spec_parse_units(&target);
    let utf16: Vec<u16> = target.encode_utf16().collect();

    // structure: same number of units, same source text per unit
    assert_eq!(
      units.len(),
      spec_units.len(),
      "unit count mismatch for {target:?}"
    );

    let mut utf8_cursor = 0usize;
    let mut utf16_cursor = 0usize;
    let mut concatenated = String::new();

    for (position, (unit, spec_original)) in units.iter().zip(spec_units.iter()).enumerate() {
      assert_eq!(
        unit.original(),
        spec_original,
        "unit {position} source mismatch for {target:?}"
      );

      // UTF-8 range slices the input back to exactly this unit's source,
      // which also proves every boundary lands on a char boundary.
      let utf8_slice = &target[unit.utf8_code_unit_start()..unit.utf8_code_unit_end()];
      assert_eq!(
        utf8_slice,
        unit.original(),
        "unit {position} utf8 range does not slice back its source for {target:?}"
      );

      // ranges are contiguous and ascending: no gaps, no overlaps, input order
      assert_eq!(
        unit.utf8_code_unit_start(),
        utf8_cursor,
        "unit {position} utf8 range is not contiguous for {target:?}"
      );
      assert_eq!(
        unit.utf16_code_unit_start(),
        utf16_cursor,
        "unit {position} utf16 range is not contiguous for {target:?}"
      );

      // UTF-16 range slices the encode_utf16 output back to the same source;
      // for 🙂 this proves the range never splits a surrogate pair.
      let utf16_slice: String =
        String::from_utf16(&utf16[unit.utf16_code_unit_start()..unit.utf16_code_unit_end()])
          .expect("utf16 range must not split a surrogate pair");
      assert_eq!(
        utf16_slice,
        unit.original(),
        "unit {position} utf16 range does not slice back its source for {target:?}"
      );

      utf8_cursor = unit.utf8_code_unit_end();
      utf16_cursor = unit.utf16_code_unit_end();
      concatenated.push_str(unit.original());
    }

    // the units tile the whole input exactly
    assert_eq!(concatenated, target, "units do not reassemble {target:?}");
    assert_eq!(
      utf8_cursor,
      target.len(),
      "utf8 ranges do not cover {target:?}"
    );
    assert_eq!(
      utf16_cursor,
      utf16.len(),
      "utf16 ranges do not cover {target:?}"
    );

    // len() counts parsed units, matching the reference structure
    assert_eq!(
      parsed.len(),
      spec_units.len(),
      "len() mismatch for {target:?}"
    );

    // get(i) lines up with the unit sequence
    for (position, spec_original) in spec_units.iter().enumerate() {
      let unit = parsed
        .get(position)
        .unwrap_or_else(|| panic!("get({position}) missing for {target:?}"));
      assert_eq!(
        unit.original(),
        spec_original,
        "get({position}) mismatch for {target:?}"
      );
    }
    assert!(
      parsed.get(spec_units.len()).is_none(),
      "get() past the end must be None for {target:?}"
    );

    cases += 1;
  }

  println!(
    "verified {cases} unit parsing/range cases: len <= 4 over a 10-character mixed alphabet"
  );
}

#[test]
fn exhaustive_all_modern_syllables_are_single_units() {
  let mut cases = 0usize;
  for index in 0..(19 * 21 * 28) {
    let syllable = char::from_u32(HANGUL_BASE + index).unwrap();
    let text = syllable.to_string();
    let parsed = Hangul::new(&text);
    assert_eq!(parsed.len(), 1, "syllable {syllable:?} must be one unit");
    let unit = parsed.get(0).unwrap();
    assert_eq!(unit.utf8_code_unit_start(), 0);
    assert_eq!(unit.utf8_code_unit_end(), 3);
    assert_eq!(unit.utf16_code_unit_start(), 0);
    assert_eq!(unit.utf16_code_unit_end(), 1);
    cases += 1;
  }
  println!("verified {cases} modern syllables: each is exactly one unit with exact ranges");
}
