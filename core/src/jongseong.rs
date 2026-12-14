const JONGSEONG_BASE: u32 = 0x11A8;
const JONGSEONG_LAST: u32 = 0x11C2;

const COMPAT_JONGSEONG_BASE: u32 = 0x3131;
const COMPAT_JONGSEONG_LAST: u32 = 0x314E;

const COMPATIBILITY_JONGSEONG_MAPPING: [u32; 27] = [
  0x3131, 0x3132, 0x3133, 0x3134, 0x3135, 0x3136, 0x3137, 0x3139, 0x313A, 0x313B, 0x313C, 0x313D,
  0x313E, 0x313F, 0x3140, 0x3141, 0x3142, 0x3144, 0x3145, 0x3146, 0x3147, 0x3148, 0x314A, 0x314B,
  0x314C, 0x314D, 0x314E,
];

const COMPLEX_JONGSEONGS: [(char, char, char); 11] = [
  ('ㄱ', 'ㅅ', 'ㄳ'),
  ('ㄴ', 'ㅈ', 'ㄵ'),
  ('ㄴ', 'ㅎ', 'ㄶ'),
  ('ㄹ', 'ㄱ', 'ㄺ'),
  ('ㄹ', 'ㅁ', 'ㄻ'),
  ('ㄹ', 'ㅂ', 'ㄼ'),
  ('ㄹ', 'ㅅ', 'ㄽ'),
  ('ㄹ', 'ㅌ', 'ㄾ'),
  ('ㄹ', 'ㅍ', 'ㄿ'),
  ('ㄹ', 'ㅎ', 'ㅀ'),
  ('ㅂ', 'ㅅ', 'ㅄ'),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jongseong {
  pub conjoining_value: char,
  pub conjoining_unicode: u32,
  pub compatibility_value: char,
  pub compatibility_unicode: u32,
}

impl Jongseong {
  #[inline]
  pub fn new(unicode: u32) -> Self {
    if (JONGSEONG_BASE..=JONGSEONG_LAST).contains(&unicode) {
      let offset = unicode - JONGSEONG_BASE;
      let compatibility_jamo = COMPATIBILITY_JONGSEONG_MAPPING[offset as usize];

      return Self {
        conjoining_value: unsafe { std::char::from_u32_unchecked(unicode) },
        conjoining_unicode: unicode,
        compatibility_value: unsafe { std::char::from_u32_unchecked(compatibility_jamo) },
        compatibility_unicode: compatibility_jamo,
      };
    }

    if (COMPAT_JONGSEONG_BASE..=COMPAT_JONGSEONG_LAST).contains(&unicode) {
      if let Some(position) = COMPATIBILITY_JONGSEONG_MAPPING
        .iter()
        .position(|&x| x == unicode)
      {
        let conjoining_jamo = JONGSEONG_BASE + position as u32;

        return Self {
          conjoining_value: unsafe { std::char::from_u32_unchecked(conjoining_jamo) },
          conjoining_unicode: conjoining_jamo,
          compatibility_value: unsafe { std::char::from_u32_unchecked(unicode) },
          compatibility_unicode: unicode,
        };
      }
    }

    panic!("유효한 종성 유니코드가 아닙니다: {}", unicode)
  }

  #[inline]
  pub fn is_conjoining_jongseong(jongseong_code: u32) -> bool {
    (JONGSEONG_BASE..=JONGSEONG_LAST).contains(&jongseong_code)
  }

  #[inline]
  pub fn is_compatibility_jongseong(unicode: u32) -> bool {
    (COMPAT_JONGSEONG_BASE..=COMPAT_JONGSEONG_LAST).contains(&unicode)
  }

  pub(crate) fn compatibility_index(ch: char) -> Option<usize> {
    COMPATIBILITY_JONGSEONG_MAPPING
      .iter()
      .position(|&unicode| unicode == ch as u32)
      .map(|index| index + 1)
  }

  pub(crate) fn complex_compatibility_index(first: char, second: char) -> Option<usize> {
    COMPLEX_JONGSEONGS
      .iter()
      .find(|&&(left, right, _)| left == first && right == second)
      .and_then(|&(_, _, compound)| Self::compatibility_index(compound))
  }

  #[inline]
  pub fn decompose_complex_jongseong(&self) -> Vec<char> {
    COMPLEX_JONGSEONGS
      .iter()
      .find(|&&(_, _, compound)| compound == self.compatibility_value)
      .map(|&(first, second, _)| vec![first, second])
      .unwrap_or_else(|| vec![self.compatibility_value])
  }
}

#[cfg(test)]
mod tests;
