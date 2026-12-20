use super::*;

#[test]
fn test_to_nfc_composes_nfd_clusters() {
  assert_eq!(to_nfc("\u{1112}\u{1161}\u{11AB}"), "한");
  assert_eq!(to_nfc("\u{1100}\u{1161}"), "가");
  assert_eq!(to_nfc("한"), "한");
}

#[test]
fn test_to_nfc_mixed_input_outputs_nfc() {
  assert_eq!(to_nfc("한\u{1112}\u{1161}\u{11AB}"), "한한");
  assert_eq!(to_nfc("A\u{1100}\u{1161}B"), "A가B");
}

#[test]
fn test_to_nfc_passthrough() {
  assert_eq!(to_nfc("ㅎㅏㄴ"), "ㅎㅏㄴ");
  assert_eq!(to_nfc("\u{1112}"), "\u{1112}");
  assert_eq!(to_nfc("\u{1161}"), "\u{1161}");
  assert_eq!(to_nfc("Hello"), "Hello");
  assert_eq!(to_nfc("🙂"), "🙂");
  assert_eq!(to_nfc(""), "");
}

#[test]
fn test_to_conjoining_jamo_decomposes_nfc() {
  assert_eq!(to_conjoining_jamo("한"), "\u{1112}\u{1161}\u{11AB}");
  assert_eq!(to_conjoining_jamo("가"), "\u{1100}\u{1161}");
}

#[test]
fn test_to_conjoining_jamo_keeps_compound_jongseong_single() {
  assert_eq!(to_conjoining_jamo("값"), "\u{1100}\u{1161}\u{11B9}");
  assert_eq!(to_conjoining_jamo("닭"), "\u{1103}\u{1161}\u{11B0}");
}

#[test]
fn test_to_conjoining_jamo_converts_compatibility_input() {
  assert_eq!(to_conjoining_jamo("ㅎㅏㄴ"), "\u{1112}\u{1161}\u{11AB}");
  assert_eq!(to_conjoining_jamo("ㄱㅏㅂㅅ"), "\u{1100}\u{1161}\u{11B9}");
}

#[test]
fn test_to_conjoining_jamo_passthrough() {
  assert_eq!(to_conjoining_jamo("Hello"), "Hello");
  assert_eq!(to_conjoining_jamo("🙂"), "🙂");
  assert_eq!(to_conjoining_jamo(""), "");
  assert_eq!(
    to_conjoining_jamo("\u{1112}\u{1161}\u{11AB}"),
    "\u{1112}\u{1161}\u{11AB}"
  );
  // invalid compatibility jamo sequences stay untouched
  assert_eq!(to_conjoining_jamo("ㅎㄴ"), "ㅎㄴ");
  assert_eq!(to_conjoining_jamo("ㅏ"), "ㅏ");
}

#[test]
fn test_to_compatibility_jamo() {
  assert_eq!(to_compatibility_jamo("한"), "ㅎㅏㄴ");
  assert_eq!(to_compatibility_jamo("값"), "ㄱㅏㅂㅅ");
  assert_eq!(to_compatibility_jamo("\u{1112}\u{1161}\u{11AB}"), "ㅎㅏㄴ");
  assert_eq!(to_compatibility_jamo("Hello 한!"), "Hello ㅎㅏㄴ!");
  assert_eq!(to_compatibility_jamo(""), "");
}

#[test]
fn test_to_compatibility_jamo_matches_disassemble() {
  for text in ["한글", "값", "\u{1100}\u{1161}\u{11AB}", "A한🙂", ""] {
    assert_eq!(
      to_compatibility_jamo(text),
      Hangul::new(text).disassemble(),
      "{text:?}"
    );
  }
}

#[test]
fn test_nfc_conjoining_roundtrip() {
  for text in ["한글", "값닭", "Hello 한!"] {
    assert_eq!(to_nfc(&to_conjoining_jamo(text)), text, "{text:?}");
  }
}

#[test]
fn test_conjoining_nfc_roundtrip() {
  let nfd = "\u{1112}\u{1161}\u{11AB}\u{1100}\u{1161}";
  assert_eq!(to_conjoining_jamo(&to_nfc(nfd)), nfd);
}

#[test]
fn test_mixed_script_transforms_only_hangul() {
  assert_eq!(to_nfc("A\u{1100}\u{1161}1🙂"), "A가1🙂");
  assert_eq!(to_conjoining_jamo("A한1🙂"), "A\u{1112}\u{1161}\u{11AB}1🙂");
  assert_eq!(to_compatibility_jamo("A한1🙂"), "Aㅎㅏㄴ1🙂");
}

#[test]
fn test_to_nfc_composes_syllable_with_trailing_jongseong() {
  // canonical NFC: an LV syllable followed by a modern conjoining jongseong composes
  assert_eq!(to_nfc("하\u{11AB}"), "한");
  assert_eq!(to_nfc("가\u{11B9}"), "값");
  assert_eq!(to_nfc("하\u{11AB}하"), "한하");
}

#[test]
fn test_to_nfc_does_not_overcompose() {
  // syllable already has a jongseong: the trailing jongseong passes through
  assert_eq!(to_nfc("한\u{11AB}"), "한\u{11AB}");
  // only one merge step: the second jongseong passes through
  assert_eq!(to_nfc("하\u{11AB}\u{11A8}"), "한\u{11A8}");
  // interrupted by another character: no composition
  assert_eq!(to_nfc("하a\u{11AB}"), "하a\u{11AB}");
}
