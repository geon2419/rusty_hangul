use super::*;

#[test]
fn test_is_conjoining_jungseong() {
  assert!(Jungseong::is_conjoining_jungseong(0x1161));
  assert!(Jungseong::is_conjoining_jungseong(0x1175));

  assert!(Jungseong::is_conjoining_jungseong(JUNGSEONG_BASE));
  assert!(Jungseong::is_conjoining_jungseong(JUNGSEONG_LAST));

  assert!(!Jungseong::is_conjoining_jungseong(0x1160));
  assert!(!Jungseong::is_conjoining_jungseong(0x1176));
  assert!(!Jungseong::is_conjoining_jungseong(0x314F));
}

#[test]
fn test_is_compatibility_jungseong() {
  assert!(Jungseong::is_compatibility_jungseong(0x314F));
  assert!(Jungseong::is_compatibility_jungseong(0x3163));

  assert!(Jungseong::is_compatibility_jungseong(COMPAT_JUNGSEONG_BASE));
  assert!(Jungseong::is_compatibility_jungseong(COMPAT_JUNGSEONG_LAST));

  assert!(!Jungseong::is_compatibility_jungseong(0x314E));
  assert!(!Jungseong::is_compatibility_jungseong(0x3164));
  assert!(!Jungseong::is_compatibility_jungseong(0x1161));
}

#[test]
fn test_jungseong_new() {
  let jungseong = Jungseong::new(0x1161);
  assert_eq!(jungseong.conjoining_unicode, 0x1161);
  assert_eq!(jungseong.conjoining_value, 'ᅡ');
  assert_eq!(jungseong.compatibility_unicode, 0x314F);
  assert_eq!(jungseong.compatibility_value, 'ㅏ');

  let jungseong = Jungseong::new(0x314F);
  assert_eq!(jungseong.conjoining_unicode, 0x1161);
  assert_eq!(jungseong.conjoining_value, 'ᅡ');
  assert_eq!(jungseong.compatibility_unicode, 0x314F);
  assert_eq!(jungseong.compatibility_value, 'ㅏ');
}

#[test]
#[should_panic(expected = "유효한 중성 유니코드가 아닙니다")]
fn test_jungseong_invalid_unicode() {
  Jungseong::new(0x3131);
}

#[test]
fn test_jungseong_conversion() {
  let jungseong = Jungseong::new('ᅡ' as u32);
  assert_eq!(jungseong.conjoining_unicode, 0x1161);
  assert_eq!(jungseong.conjoining_value, 'ᅡ');
  assert_eq!(jungseong.compatibility_unicode, 0x314F);
  assert_eq!(jungseong.compatibility_value, 'ㅏ');
}

#[test]
fn test_jungseong_from_compatibility() {
  let jungseong = Jungseong::new('ㅏ' as u32);
  assert_eq!(jungseong.conjoining_unicode, 0x1161);
  assert_eq!(jungseong.conjoining_value, 'ᅡ');
  assert_eq!(jungseong.compatibility_unicode, 0x314F);
  assert_eq!(jungseong.compatibility_value, 'ㅏ');
}
