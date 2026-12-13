use crate::choseong::Choseong;
use crate::jongseong::Jongseong;
use crate::jungseong::Jungseong;
use crate::nfc::Nfc;
use crate::nfd::Nfd;

/// One NFC or NFD Hangul syllable with choseong, jungseong, and optional jongseong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HangulLetter {
  value_chars: [char; 3],
  unicode_codes: [u32; 3],
  len: u8,
  nfc: Option<char>,
  pub choseong: Choseong,
  pub jungseong: Jungseong,
  pub jongseong: Option<Jongseong>,
}

impl HangulLetter {
  pub fn parse(string: &str) -> Option<Self> {
    if Nfc::is_nfc_hangul(string) {
      let ch = string.chars().next().unwrap();
      let unicode = ch as u32;
      let Nfd(cho, jung, jong) = Nfd::normalize(unicode).unwrap();
      let mut value_chars = ['\0'; 3];
      let mut unicode_codes = [0u32; 3];
      value_chars[0] = ch;
      unicode_codes[0] = unicode;

      return Some(Self {
        value_chars,
        unicode_codes,
        len: 1,
        nfc: Some(ch),
        choseong: Choseong::new(cho),
        jungseong: Jungseong::new(jung),
        jongseong: jong.map(Jongseong::new),
      });
    }

    if Nfd::is_nfd_hangul(string) {
      let mut value_chars = ['\0'; 3];
      let mut unicode_codes = [0u32; 3];
      let mut len: u8 = 0;

      for ch in string.chars() {
        let index = len as usize;
        value_chars[index] = ch;
        unicode_codes[index] = ch as u32;
        len += 1;
      }

      let choseong = Choseong::new(value_chars[0] as u32);
      let jungseong = Jungseong::new(value_chars[1] as u32);
      let jongseong = if len == 3 {
        Some(Jongseong::new(value_chars[2] as u32))
      } else {
        None
      };

      return Some(Self {
        value_chars,
        unicode_codes,
        len,
        nfc: None,
        choseong,
        jungseong,
        jongseong,
      });
    }

    return None;
  }

  pub fn parse_from_char(nfc_char: char) -> Option<Self> {
    if Nfc::is_nfc_hangul_char(nfc_char) {
      let unicode = nfc_char as u32;
      let Nfd(cho, jung, jong) = Nfd::normalize(unicode).unwrap();
      let mut value_chars = ['\0'; 3];
      let mut unicode_codes = [0u32; 3];
      value_chars[0] = nfc_char;
      unicode_codes[0] = unicode;

      return Some(Self {
        value_chars,
        unicode_codes,
        len: 1,
        nfc: Some(nfc_char),
        choseong: Choseong::new(cho),
        jungseong: Jungseong::new(jung),
        jongseong: jong.map(Jongseong::new),
      });
    }
    None
  }

  pub fn value_chars(&self) -> &[char] {
    &self.value_chars[..self.len as usize]
  }

  pub fn unicode_codes(&self) -> &[u32] {
    &self.unicode_codes[..self.len as usize]
  }

  pub fn value_nfc(&self) -> Option<char> {
    self.nfc
  }

  pub fn value_string(&self) -> String {
    self.value_chars().iter().collect()
  }

  pub fn append_disassembled(&self, output: &mut String) {
    for ch in self.disassembled_chars() {
      output.push(ch);
    }
  }

  pub fn push_disassembled_chars(&self, output: &mut Vec<char>) {
    output.push(self.choseong.compatibility_value);
    output.push(self.jungseong.compatibility_value);

    if let Some(ref jong) = self.jongseong {
      output.extend(jong.decompose_complex_jongseong());
    }
  }

  pub fn disassembled_chars(&self) -> Vec<char> {
    let mut chars = Vec::with_capacity(4);
    self.push_disassembled_chars(&mut chars);
    chars
  }

  pub fn disassemble(&self) -> String {
    let mut result = String::with_capacity(4);

    self.append_disassembled(&mut result);

    result
  }

  pub fn has_batchim(&self) -> bool {
    self.jongseong.is_some()
  }
}

#[cfg(test)]
mod tests;
