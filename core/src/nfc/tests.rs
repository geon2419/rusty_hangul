use super::*;

#[test]
fn test_is_complete_hangul() {
  assert!(Nfc::is_complete_hangul(0xAC00));
  assert!(Nfc::is_complete_hangul(0xB098));
  assert!(Nfc::is_complete_hangul(0xB2E4));
  assert!(Nfc::is_complete_hangul(0xD7A3));

  assert!(!Nfc::is_complete_hangul(0xABFF));
  assert!(!Nfc::is_complete_hangul(0xD7A4));
  assert!(!Nfc::is_complete_hangul(0x3131));
  assert!(!Nfc::is_complete_hangul(0x1100));
  assert!(!Nfc::is_complete_hangul(0x0041));
}

#[test]
fn test_is_nfc_hangul() {
  assert!(Nfc::is_nfc_hangul("가"));
  assert!(Nfc::is_nfc_hangul("힣"));
  assert!(Nfc::is_nfc_hangul("한"));
  assert!(Nfc::is_nfc_hangul("글"));
  assert!(Nfc::is_nfc_hangul("놀"));

  assert!(!Nfc::is_nfc_hangul(""));
  assert!(!Nfc::is_nfc_hangul("가나"));
  assert!(!Nfc::is_nfc_hangul("a"));
  assert!(!Nfc::is_nfc_hangul("ㄱ"));
  assert!(!Nfc::is_nfc_hangul("ᄀ"));

  let nfd_ga = "\u{1100}\u{1161}";
  assert!(!Nfc::is_nfc_hangul(nfd_ga));
}
