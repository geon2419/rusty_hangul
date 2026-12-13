use std::error::Error;
use std::fmt;

use crate::choseong::Choseong;
use crate::jongseong::Jongseong;
use crate::jungseong::Jungseong;
use crate::nfc::Nfc;

const HANGUL_BASE: u32 = 0xAC00;

// const CHOSEONG_COUNT: u32 = 0x13;
const JUNGSEONG_COUNT: u32 = 0x15;
const JONGSEONG_COUNT: u32 = 0x1C;

const CHOSEONG_BASE: u32 = 0x1100;
const JUNGSEONG_BASE: u32 = 0x1161;
const JONGSEONG_BASE: u32 = 0x11A8;

const JUNGSEONG_AND_JONGSEONG_NUMBER_OF_CASES: u32 = JUNGSEONG_COUNT * JONGSEONG_COUNT;

pub struct Nfd(pub u32, pub u32, pub Option<u32>);

#[derive(Debug)]
pub enum NormalizeError {
  InvalidHangul,
}

impl fmt::Display for NormalizeError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      NormalizeError::InvalidHangul => write!(f, "Not a valid hangul character"),
    }
  }
}

impl Error for NormalizeError {}

impl Nfd {
  pub fn normalize(nfc_letter_unicode: u32) -> Result<Self, NormalizeError> {
    if !Nfc::is_complete_hangul(nfc_letter_unicode) {
      return Err(NormalizeError::InvalidHangul);
    }

    let hangul_code = nfc_letter_unicode - HANGUL_BASE;

    let choseong_index = hangul_code / (JUNGSEONG_AND_JONGSEONG_NUMBER_OF_CASES);
    let jungseong_index = (hangul_code % JUNGSEONG_AND_JONGSEONG_NUMBER_OF_CASES) / JONGSEONG_COUNT;
    let jongseong_index = hangul_code % JONGSEONG_COUNT;

    let choseong = CHOSEONG_BASE + choseong_index;
    let jungseong = JUNGSEONG_BASE + jungseong_index;
    let jongseong = if jongseong_index > 0 {
      Some(JONGSEONG_BASE + jongseong_index - 1)
    } else {
      None
    };

    Ok(Self(choseong, jungseong, jongseong))
  }

  pub fn is_nfd_hangul(string: &str) -> bool {
    let chars: Vec<char> = string.chars().collect();
    let chars_len = chars.len();

    if chars_len != 2 && chars_len != 3 {
      return false;
    }

    let choseong_unicode = chars[0] as u32;
    let jungseong_unicode = chars[1] as u32;

    if !Choseong::is_conjoining_choseong(choseong_unicode) {
      return false;
    }

    if !Jungseong::is_conjoining_jungseong(jungseong_unicode) {
      return false;
    }

    if chars_len == 3 {
      let jongseong_unicode = chars[2] as u32;
      if !Jongseong::is_conjoining_jongseong(jongseong_unicode) {
        return false;
      }
    }

    true
  }
}

#[cfg(test)]
mod tests;
