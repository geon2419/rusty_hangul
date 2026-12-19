use super::*;

fn match_at(
  unit_start: usize,
  unit_end: usize,
  utf8_code_unit_start: usize,
  utf8_code_unit_end: usize,
  utf16_code_unit_start: usize,
  utf16_code_unit_end: usize,
) -> ChoseongMatch {
  ChoseongMatch {
    unit_start,
    unit_end,
    utf8_code_unit_start,
    utf8_code_unit_end,
    utf16_code_unit_start,
    utf16_code_unit_end,
  }
}

#[test]
fn test_choseong_query_finds_hangul() {
  let text = Hangul::new("한글날");
  assert_eq!(
    text.find_choseong("ㅎ"),
    Some(match_at(0, 1, 0, "한".len(), 0, 1))
  );
  assert_eq!(
    text.find_choseong("ㅎㄱ"),
    Some(match_at(0, 2, 0, "한글".len(), 0, 2))
  );
  assert_eq!(text.find_choseong("ㅎㄴ"), None);
  assert!(text.contains_choseong("ㅎㄱ"));
  assert!(!text.contains_choseong("ㅎㄴ"));
}

#[test]
fn test_progressive_syllable_query() {
  let text = Hangul::new("한글");
  assert_eq!(
    text.find_choseong("한ㄱ"),
    Some(match_at(0, 2, 0, "한글".len(), 0, 2))
  );
  assert_eq!(
    text.find_choseong("한글"),
    Some(match_at(0, 2, 0, "한글".len(), 0, 2))
  );
  assert_eq!(
    text.find_choseong("하ㄱ"),
    Some(match_at(0, 2, 0, "한글".len(), 0, 2))
  );
  assert_eq!(text.find_choseong("한ㄴ"), None);
}

#[test]
fn test_first_match_and_overlap() {
  let text = Hangul::new("가가");
  assert_eq!(
    text.find_choseong("ㄱ"),
    Some(match_at(0, 1, 0, "가".len(), 0, 1))
  );
  assert_eq!(
    text.find_choseong("ㄱㄱ"),
    Some(match_at(0, 2, 0, "가가".len(), 0, 2))
  );
}

#[test]
fn test_mixed_text_and_whitespace() {
  let text = Hangul::new("A한글");
  assert_eq!(
    text.find_choseong("Aㅎㄱ"),
    Some(match_at(0, 3, 0, "A한글".len(), 0, 3))
  );
  assert_eq!(
    text.find_choseong("ㅎㄱ"),
    Some(match_at(1, 3, "A".len(), "A한글".len(), 1, 3))
  );
  assert_eq!(Hangul::new("한 글").find_choseong("ㅎㄱ"), None);
  assert!(Hangul::new("한 글").contains_choseong("ㅎ ㄱ"));
}

#[test]
fn test_nfd_and_empty() {
  let nfd = Hangul::new("\u{1100}\u{1161}\u{11AB}");
  assert_eq!(
    nfd.find_choseong("ㄱ"),
    Some(match_at(0, 1, 0, nfd.original().len(), 0, 3))
  );
  assert_eq!(
    nfd.find_choseong("간"),
    Some(match_at(0, 1, 0, nfd.original().len(), 0, 3))
  );
  assert_eq!(Hangul::new("한글").find_choseong(""), None);
  assert_eq!(Hangul::new("").find_choseong("ㄱ"), None);
  assert_eq!(Hangul::new("가").find_choseong("ㄱㄱ"), None);
}

#[test]
fn test_compound_jongseong_prefix() {
  let text = Hangul::new("값");
  assert!(text.contains_choseong("ㄱ"));
  assert!(text.contains_choseong("가"));
  assert!(text.contains_choseong("갑"));
  assert!(text.contains_choseong("값"));
  assert!(!text.contains_choseong("간"));
}

fn assert_slice(text: &str, query: &str, expected: &str) {
  let hangul = Hangul::new(text);
  let found = hangul.find_choseong(query).expect(query);
  assert_eq!(
    &hangul.original()[found.utf8_code_unit_start..found.utf8_code_unit_end],
    expected,
    "UTF-8 code unit slice mismatch for {text:?} / {query:?}"
  );
  let utf16: Vec<u16> = hangul
    .original()
    .encode_utf16()
    .skip(found.utf16_code_unit_start)
    .take(found.utf16_code_unit_end - found.utf16_code_unit_start)
    .collect();
  assert_eq!(
    String::from_utf16(&utf16).expect("match range must not split a surrogate pair"),
    expected,
    "UTF-16 code unit slice mismatch for {text:?} / {query:?}"
  );
  assert!(hangul.contains_choseong(query));
}

#[test]
fn test_match_utf8_code_unit_range_slices_original() {
  assert_slice("한글날", "ㅎㄱ", "한글");
  assert_slice("A한글", "ㅎㄱ", "한글");
  assert_slice("한글날", "날", "날");
}

#[test]
fn test_match_utf16_code_unit_range_with_non_bmp_prefix() {
  let text = "🙂 한글";
  let found = Hangul::new(text).find_choseong("ㅎㄱ").unwrap();
  assert_eq!((found.unit_start, found.unit_end), (2, 4));
  assert_eq!(
    (found.utf8_code_unit_start, found.utf8_code_unit_end),
    (5, 11)
  );
  assert_eq!(
    (found.utf16_code_unit_start, found.utf16_code_unit_end),
    (3, 5)
  );

  let utf16: Vec<u16> = text.encode_utf16().collect();
  assert_eq!(
    String::from_utf16(&utf16[found.utf16_code_unit_start..found.utf16_code_unit_end]).unwrap(),
    "한글"
  );
}

#[test]
fn test_tense_choseong_does_not_match_plain() {
  let text = Hangul::new("꿈");
  assert!(text.contains_choseong("ㄲ"));
  assert!(text.contains_choseong("꾸"));
  assert!(!text.contains_choseong("ㄱ"));
  assert!(!text.contains_choseong("구"));
  assert!(Hangul::new("가").contains_choseong("ㄱ"));
  assert!(!Hangul::new("가").contains_choseong("ㄲ"));
}

#[test]
fn test_compound_jungseong_is_not_split() {
  let text = Hangul::new("과");
  assert!(text.contains_choseong("ㄱ"));
  assert!(text.contains_choseong("과"));
  assert!(!text.contains_choseong("고"));
  assert!(!text.contains_choseong("ㄱㅗ"));
}

#[test]
fn test_nfd_query_and_conjoining_choseong() {
  let nfd_gan = "\u{1100}\u{1161}\u{11AB}";
  assert!(Hangul::new("간").contains_choseong(nfd_gan));
  assert!(Hangul::new("한글").contains_choseong("\u{1112}"));
  assert!(Hangul::new("가").contains_choseong("\u{1100}"));
  assert_eq!(
    Hangul::new("가").find_choseong("\u{1100}"),
    Some(match_at(0, 1, 0, "가".len(), 0, 1))
  );
}

#[test]
fn test_non_hangul_and_vowel_queries() {
  assert!(!Hangul::new("Hello").contains_choseong("한"));
  assert!(!Hangul::new("가").contains_choseong("ㅏ"));
  assert!(Hangul::new("Hello").contains_choseong("ell"));
  assert!(!Hangul::new("Hello").contains_choseong("ELL"));
}

#[test]
fn test_find_choseong_all_empty_and_single() {
  let text = Hangul::new("한글날");
  assert_eq!(text.find_choseong_all("ㅎㄴ"), Vec::new());
  assert_eq!(text.find_choseong_all(""), Vec::new());
  assert_eq!(Hangul::new("").find_choseong_all("ㄱ"), Vec::new());
  assert_eq!(Hangul::new("가").find_choseong_all("ㄱㄱ"), Vec::new());

  assert_eq!(
    text.find_choseong_all("ㅎㄱ"),
    vec![match_at(0, 2, 0, "한글".len(), 0, 2)]
  );
  assert_eq!(
    text.find_choseong_all("ㅎㄱ").first().copied(),
    text.find_choseong("ㅎㄱ")
  );
}

#[test]
fn test_find_choseong_all_multiple_in_order() {
  let text = Hangul::new("한글 공부 한국어");
  let matches = text.find_choseong_all("ㅎㄱ");
  assert_eq!(matches.len(), 2);
  assert!(matches[0].unit_start < matches[1].unit_start);
  assert_eq!(
    &text.original()[matches[0].utf8_code_unit_start..matches[0].utf8_code_unit_end],
    "한글"
  );
  assert_eq!(
    &text.original()[matches[1].utf8_code_unit_start..matches[1].utf8_code_unit_end],
    "한국"
  );
}

#[test]
fn test_find_choseong_all_includes_overlaps() {
  let text = Hangul::new("가가가");
  let matches = text.find_choseong_all("ㄱㄱ");
  assert_eq!(
    matches,
    vec![
      match_at(0, 2, 0, "가가".len(), 0, 2),
      match_at(1, 3, "가".len(), "가가가".len(), 1, 3),
    ]
  );

  let single = text.find_choseong_all("ㄱ");
  assert_eq!(single.len(), 3);
  assert_eq!(
    single
      .iter()
      .map(|found| found.unit_start)
      .collect::<Vec<_>>(),
    vec![0, 1, 2]
  );
}

#[test]
fn test_find_choseong_all_nfd_and_exact_text() {
  let nfd = Hangul::new("\u{1100}\u{1161}\u{11AB}\u{1100}\u{1161}\u{11AB}");
  let matches = nfd.find_choseong_all("간");
  assert_eq!(matches.len(), 2);
  assert_eq!(matches[0].unit_start, 0);
  assert_eq!(matches[1].unit_start, 1);

  assert_eq!(
    Hangul::new("Hello hello").find_choseong_all("hello").len(),
    1
  );
  assert_eq!(
    Hangul::new("Hello hello").find_choseong_all("ello").len(),
    2
  );
}

#[test]
fn test_find_choseong_all_first_element_matches_find_choseong() {
  let samples = [
    ("한글날 한글", "ㅎㄱ"),
    ("가가가", "ㄱㄱ"),
    ("A한글A한글", "ㅎㄱ"),
    ("🙂 한글 한글", "ㅎㄱ"),
    ("한글", "ㅎㄴ"),
    ("", ""),
  ];
  for (text, query) in samples {
    let hangul = Hangul::new(text);
    assert_eq!(
      hangul.find_choseong_all(query).first().copied(),
      hangul.find_choseong(query),
      "{text:?} / {query:?}"
    );
  }
}

#[test]
fn test_emoji_unit_and_contains_matches_find() {
  let text = Hangul::new("가🙂나");
  assert_slice("가🙂나", "ㄱ🙂ㄴ", "가🙂나");
  assert!(!text.contains_choseong("ㄱㄴ"));

  let samples = [
    ("한글날", "ㅎㄱ"),
    ("한글날", "ㅎㄴ"),
    ("꿈", "ㄱ"),
    ("과", "고"),
    ("Hello", "한"),
    ("", "ㄱ"),
    ("한글", ""),
  ];
  for (text, query) in samples {
    let hangul = Hangul::new(text);
    assert_eq!(
      hangul.contains_choseong(query),
      hangul.find_choseong(query).is_some(),
      "{text:?} / {query:?}"
    );
  }
}
