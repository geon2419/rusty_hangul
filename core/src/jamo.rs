#[inline]
pub(crate) fn jamo_char(unicode: u32) -> char {
  std::char::from_u32(unicode).expect("valid Hangul jamo unicode")
}
