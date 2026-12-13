use super::*;

#[test]
fn test_is_conjoining_jongseong() {
  assert!(Jongseong::is_conjoining_jongseong(0x11A8));
  assert!(Jongseong::is_conjoining_jongseong(0x11B8));
  assert!(Jongseong::is_conjoining_jongseong(0x11C2));

  assert!(!Jongseong::is_conjoining_jongseong(0x11A7));
  assert!(!Jongseong::is_conjoining_jongseong(0x11C3));
  assert!(!Jongseong::is_conjoining_jongseong(0x3131));
}

#[test]
fn test_is_compatibility_jongseong() {
  assert!(Jongseong::is_compatibility_jongseong(0x3131));
  assert!(Jongseong::is_compatibility_jongseong(0x3137));
  assert!(Jongseong::is_compatibility_jongseong(0x314E));

  assert!(!Jongseong::is_compatibility_jongseong(0x3130));
  assert!(!Jongseong::is_compatibility_jongseong(0x314F));
  assert!(!Jongseong::is_compatibility_jongseong(0x11A8));
}

#[test]
fn test_new_from_conjoining_jamo() {
  let jongseong = Jongseong::new(0x11A8);
  assert_eq!(jongseong.conjoining_unicode, 0x11A8);
  assert_eq!(jongseong.conjoining_value, 'ᆨ');
  assert_eq!(jongseong.compatibility_unicode, 0x3131);
  assert_eq!(jongseong.compatibility_value, 'ㄱ');

  let jongseong = Jongseong::new(0x11AC);
  assert_eq!(jongseong.conjoining_unicode, 0x11AC);
  assert_eq!(jongseong.conjoining_value, 'ᆬ');
  assert_eq!(jongseong.compatibility_unicode, 0x3135);
  assert_eq!(jongseong.compatibility_value, 'ㄵ');
}

#[test]
fn test_new_from_compatibility_jamo() {
  let jongseong = Jongseong::new(0x3131);
  assert_eq!(jongseong.conjoining_unicode, 0x11A8);
  assert_eq!(jongseong.conjoining_value, 'ᆨ');
  assert_eq!(jongseong.compatibility_unicode, 0x3131);
  assert_eq!(jongseong.compatibility_value, 'ㄱ');

  let jongseong = Jongseong::new(0x3135);
  assert_eq!(jongseong.conjoining_unicode, 0x11AC);
  assert_eq!(jongseong.conjoining_value, 'ᆬ');
  assert_eq!(jongseong.compatibility_unicode, 0x3135);
  assert_eq!(jongseong.compatibility_value, 'ㄵ');
}

#[test]
fn test_decompose_complex_jongseong() {
  assert_eq!(
    Jongseong::new(0x3133).decompose_complex_jongseong(),
    vec!['ㄱ', 'ㅅ']
  );
  assert_eq!(
    Jongseong::new(0x3135).decompose_complex_jongseong(),
    vec!['ㄴ', 'ㅈ']
  );
  assert_eq!(
    Jongseong::new(0x3136).decompose_complex_jongseong(),
    vec!['ㄴ', 'ㅎ']
  );
  assert_eq!(
    Jongseong::new(0x313A).decompose_complex_jongseong(),
    vec!['ㄹ', 'ㄱ']
  );
  assert_eq!(
    Jongseong::new(0x313B).decompose_complex_jongseong(),
    vec!['ㄹ', 'ㅁ']
  );
  assert_eq!(
    Jongseong::new(0x313C).decompose_complex_jongseong(),
    vec!['ㄹ', 'ㅂ']
  );
  assert_eq!(
    Jongseong::new(0x313D).decompose_complex_jongseong(),
    vec!['ㄹ', 'ㅅ']
  );
  assert_eq!(
    Jongseong::new(0x313E).decompose_complex_jongseong(),
    vec!['ㄹ', 'ㅌ']
  );
  assert_eq!(
    Jongseong::new(0x313F).decompose_complex_jongseong(),
    vec!['ㄹ', 'ㅍ']
  );
  assert_eq!(
    Jongseong::new(0x3140).decompose_complex_jongseong(),
    vec!['ㄹ', 'ㅎ']
  );
  assert_eq!(
    Jongseong::new(0x3144).decompose_complex_jongseong(),
    vec!['ㅂ', 'ㅅ']
  );

  assert_eq!(
    Jongseong::new(0x3131).decompose_complex_jongseong(),
    vec!['ㄱ']
  );
  assert_eq!(
    Jongseong::new(0x3134).decompose_complex_jongseong(),
    vec!['ㄴ']
  );
  assert_eq!(
    Jongseong::new(0x3139).decompose_complex_jongseong(),
    vec!['ㄹ']
  );
}

#[test]
#[should_panic(expected = "유효한 종성 유니코드가 아닙니다")]
fn test_invalid_unicode() {
  Jongseong::new(0x1100);
}
