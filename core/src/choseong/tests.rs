use super::*;

#[test]
fn test_is_conjoining_choseong() {
  assert!(Choseong::is_conjoining_choseong(0x1100));
  assert!(Choseong::is_conjoining_choseong(0x1112));

  assert!(Choseong::is_conjoining_choseong(CHOSEONG_BASE));
  assert!(Choseong::is_conjoining_choseong(CHOSEONG_LAST));

  assert!(!Choseong::is_conjoining_choseong(CHOSEONG_BASE - 1));
  assert!(!Choseong::is_conjoining_choseong(CHOSEONG_LAST + 1));
  assert!(!Choseong::is_conjoining_choseong(0x1113));
}

#[test]
fn test_is_compatibility_choseong() {
  assert!(Choseong::is_compatibility_choseong(0x3131));
  assert!(Choseong::is_compatibility_choseong(0x314E));

  assert!(Choseong::is_compatibility_choseong(COMPAT_CHOSEONG_BASE));
  assert!(Choseong::is_compatibility_choseong(COMPAT_CHOSEONG_LAST));

  assert!(!Choseong::is_compatibility_choseong(
    COMPAT_CHOSEONG_BASE - 1
  ));
  assert!(!Choseong::is_compatibility_choseong(
    COMPAT_CHOSEONG_LAST + 1
  ));
  assert!(!Choseong::is_compatibility_choseong(0x314F));
  assert!(!Choseong::is_compatibility_choseong(0xAC00));
}

#[test]
fn test_choseong_construction_from_conjoining() {
  let choseong = Choseong::new(0x1100);
  assert_eq!(choseong.conjoining_unicode, 0x1100);
  assert_eq!(choseong.conjoining_value, 'ᄀ');
  assert_eq!(choseong.compatibility_unicode, 0x3131);
  assert_eq!(choseong.compatibility_value, 'ㄱ');

  let choseong = Choseong::new(0x1112);
  assert_eq!(choseong.conjoining_unicode, 0x1112);
  assert_eq!(choseong.conjoining_value, 'ᄒ');
  assert_eq!(choseong.compatibility_unicode, 0x314E);
  assert_eq!(choseong.compatibility_value, 'ㅎ');
}

#[test]
fn test_choseong_construction_from_compatibility() {
  let choseong = Choseong::new(0x3131);
  assert_eq!(choseong.conjoining_unicode, 0x1100);
  assert_eq!(choseong.conjoining_value, 'ᄀ');
  assert_eq!(choseong.compatibility_unicode, 0x3131);
  assert_eq!(choseong.compatibility_value, 'ㄱ');

  let choseong = Choseong::new(0x314E);
  assert_eq!(choseong.conjoining_unicode, 0x1112);
  assert_eq!(choseong.conjoining_value, 'ᄒ');
  assert_eq!(choseong.compatibility_unicode, 0x314E);
  assert_eq!(choseong.compatibility_value, 'ㅎ');
}

#[test]
#[should_panic(expected = "유효한 초성 유니코드가 아닙니다")]
fn test_invalid_unicode_should_panic() {
  Choseong::new(0xAC00);
}
