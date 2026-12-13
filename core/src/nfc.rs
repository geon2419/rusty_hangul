const HANGUL_BASE: u32 = 0xAC00;
const HANGUL_LAST: u32 = 0xD7A3;

pub struct Nfc;

impl Nfc {
  pub fn is_nfc_hangul(string: &str) -> bool {
    let mut chars = string.chars();

    if chars.clone().count() != 1 {
      return false;
    }

    let unicode = chars.next().unwrap() as u32;
    Self::is_complete_hangul(unicode)
  }

  pub fn is_nfc_hangul_char(ch: char) -> bool {
    let code = ch as u32;
    (HANGUL_BASE..=HANGUL_LAST).contains(&code)
  }

  pub fn is_complete_hangul(unicode: u32) -> bool {
    HANGUL_BASE <= unicode && unicode <= HANGUL_LAST
  }
}

#[cfg(test)]
mod tests;
