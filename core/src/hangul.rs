use std::fmt;
use std::sync::OnceLock;

use crate::choseong::Choseong;
use crate::hangul_letter::HangulLetter;
use crate::jongseong::Jongseong;
use crate::josa::{JosaError, JosaPair};
use crate::jungseong::Jungseong;

#[derive(Clone)]
struct CharUnit {
  hangul: Option<HangulLetter>,
  start_byte: usize,
  end_byte: usize,
  start_utf16: usize,
  end_utf16: usize,
}

/// One parsed slot in a [`Hangul`] value: a Hangul syllable or a single other character.
///
/// NFD jamo that form one syllable (`ᄀ` + `ᅡ` + `ᆫ`) occupy a single unit.
/// [`HangulUnit::original`] is the source slice for that whole slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HangulUnit<'a> {
  original: &'a str,
  letter: Option<&'a HangulLetter>,
  start_byte: usize,
  end_byte: usize,
  start_utf16: usize,
  end_utf16: usize,
}

impl<'a> HangulUnit<'a> {
  /// Source text occupied by this unit.
  ///
  /// For an NFD syllable this is every jamo in the cluster, not just the first.
  pub fn original(&self) -> &'a str {
    self.original
  }

  /// Parsed Hangul letter when this unit is a syllable.
  pub fn letter(&self) -> Option<&'a HangulLetter> {
    self.letter
  }

  /// Whether this unit is an NFC or NFD Hangul syllable.
  pub fn is_hangul(&self) -> bool {
    self.letter.is_some()
  }

  /// Compatibility jamo for a syllable, or the original characters otherwise.
  pub fn disassembled_chars(&self) -> Vec<char> {
    match self.letter {
      Some(letter) => letter.disassembled_chars(),
      None => self.original.chars().collect(),
    }
  }

  /// Inclusive-exclusive byte range start in [`Hangul::original`].
  pub fn byte_start(&self) -> usize {
    self.start_byte
  }

  /// Inclusive-exclusive byte range end in [`Hangul::original`].
  pub fn byte_end(&self) -> usize {
    self.end_byte
  }

  /// Inclusive-exclusive UTF-16 code unit range start in the source string's UTF-16 representation.
  pub fn utf16_start(&self) -> usize {
    self.start_utf16
  }

  /// Inclusive-exclusive UTF-16 code unit range end in the source string's UTF-16 representation.
  pub fn utf16_end(&self) -> usize {
    self.end_utf16
  }
}

impl CharUnit {
  fn source<'a>(&self, text: &'a str) -> &'a str {
    &text[self.start_byte..self.end_byte]
  }

  fn as_unit<'a>(&'a self, text: &'a str) -> HangulUnit<'a> {
    HangulUnit {
      original: self.source(text),
      letter: self.hangul.as_ref(),
      start_byte: self.start_byte,
      end_byte: self.end_byte,
      start_utf16: self.start_utf16,
      end_utf16: self.end_utf16,
    }
  }
}

/// Parsed Hangul text: NFC syllables, NFD jamo clusters, and other characters.
///
/// Unit count ([`Hangul::len`]) is the number of parsed slots, not UTF-8 bytes.
pub struct Hangul {
  char_units: Vec<CharUnit>,
  original: String,
  disassembled_cache: OnceLock<String>,
  choseong_cache: OnceLock<String>,
  groups_cache: OnceLock<Vec<Vec<char>>>,
}

impl Hangul {
  /// Parse `string` into Hangul syllables and other character units.
  pub fn new(string: &str) -> Self {
    Self {
      char_units: Self::parse_char_units(string),
      original: string.to_string(),
      disassembled_cache: OnceLock::new(),
      choseong_cache: OnceLock::new(),
      groups_cache: OnceLock::new(),
    }
  }

  fn parse_char_units(string: &str) -> Vec<CharUnit> {
    let mut char_units = Vec::with_capacity(string.chars().count());
    let mut chars = string.char_indices().peekable();
    let mut utf16_cursor = 0usize;

    while let Some((start_byte, ch)) = chars.next() {
      let start_utf16 = utf16_cursor;
      utf16_cursor += ch.len_utf16();
      if let Some(letter) = HangulLetter::parse_from_char(ch) {
        char_units.push(CharUnit {
          hangul: Some(letter),
          start_byte,
          end_byte: start_byte + ch.len_utf8(),
          start_utf16,
          end_utf16: utf16_cursor,
        });
        continue;
      }

      if Choseong::is_conjoining_choseong(ch as u32) {
        if let Some(&(_, jung)) = chars.peek() {
          if Jungseong::is_conjoining_jungseong(jung as u32) {
            let (jung_start_byte, jung) = chars.next().unwrap();
            utf16_cursor += jung.len_utf16();

            let mut syllable = String::with_capacity(3);
            syllable.push(ch);
            syllable.push(jung);
            let mut end_byte = jung_start_byte + jung.len_utf8();

            if let Some(&(jong_start_byte, jong)) = chars.peek() {
              if Jongseong::is_conjoining_jongseong(jong as u32) {
                chars.next();
                utf16_cursor += jong.len_utf16();
                syllable.push(jong);
                end_byte = jong_start_byte + jong.len_utf8();
              }
            }

            let letter = HangulLetter::parse(&syllable)
              .expect("choseong+jungseong(+jongseong) must form a valid NFD syllable");

            char_units.push(CharUnit {
              hangul: Some(letter),
              start_byte,
              end_byte,
              start_utf16,
              end_utf16: utf16_cursor,
            });
            continue;
          }
        }
      }

      char_units.push(CharUnit {
        hangul: None,
        start_byte,
        end_byte: start_byte + ch.len_utf8(),
        start_utf16,
        end_utf16: utf16_cursor,
      });
    }

    char_units
  }

  /// Source string passed to [`Hangul::new`].
  pub fn original(&self) -> &str {
    &self.original
  }

  /// Number of parsed units (NFC syllable or one NFD jamo cluster).
  pub fn len(&self) -> usize {
    self.char_units.len()
  }

  pub fn is_empty(&self) -> bool {
    self.char_units.is_empty()
  }

  /// Unit at `index`, if it exists.
  pub fn get(&self, index: usize) -> Option<HangulUnit<'_>> {
    self
      .char_units
      .get(index)
      .map(|unit| unit.as_unit(&self.original))
  }

  /// Iterate every parsed unit in order.
  pub fn units(&self) -> impl ExactSizeIterator<Item = HangulUnit<'_>> + '_ {
    self
      .char_units
      .iter()
      .map(|unit| unit.as_unit(&self.original))
  }

  /// Iterate Hangul syllables only, skipping non-Hangul units.
  pub fn letters(&self) -> impl Iterator<Item = &HangulLetter> + '_ {
    self
      .char_units
      .iter()
      .filter_map(|unit| unit.hangul.as_ref())
  }

  /// Compatibility jamo string. Non-Hangul characters are kept as-is.
  pub fn disassemble(&self) -> String {
    self
      .disassembled_cache
      .get_or_init(|| self.disassemble_uncached())
      .clone()
  }

  /// Choseong of each syllable. Non-Hangul characters are kept as-is.
  pub fn get_choseong(&self) -> String {
    self
      .choseong_cache
      .get_or_init(|| self.choseong_uncached())
      .clone()
  }

  /// Per-unit jamo groups. Compound batchim is split (`값` → `['ㄱ', 'ㅏ', 'ㅂ', 'ㅅ']`).
  pub fn disassemble_to_groups(&self) -> Vec<Vec<char>> {
    self
      .groups_cache
      .get_or_init(|| self.disassemble_to_groups_uncached())
      .clone()
  }

  /// Whether the last Hangul syllable has a batchim (final consonant).
  pub fn has_batchim(&self) -> bool {
    self
      .last_hangul_letter()
      .map(HangulLetter::has_batchim)
      .unwrap_or(false)
  }

  /// Particle from a pair such as `"을/를"`, chosen from the last Hangul syllable.
  pub fn josa_particle(&self, pair: &str) -> Result<&'static str, JosaError> {
    let pair = JosaPair::parse(pair).ok_or_else(|| JosaError::InvalidPair(pair.to_owned()))?;
    let last_letter = self.last_hangul_letter();
    let has_batchim = last_letter.map(HangulLetter::has_batchim).unwrap_or(false);
    let has_rieul_batchim = last_letter
      .and_then(|letter| letter.jongseong.as_ref())
      .map(|jongseong| jongseong.compatibility_value == 'ㄹ')
      .unwrap_or(false);
    Ok(pair.select(has_batchim, has_rieul_batchim))
  }

  /// Whether [`Hangul::find_choseong`] finds `query`.
  pub fn contains_choseong(&self, query: &str) -> bool {
    self.find_choseong(query).is_some()
  }

  /// First span matching a choseong or progressive syllable prefix query.
  pub fn find_choseong(&self, query: &str) -> Option<crate::ChoseongMatch> {
    crate::choseong_search::find_choseong(self, query)
  }

  /// Source text with the matching josa inserted after the last Hangul syllable.
  pub fn josa(&self, pair: &str) -> Result<String, JosaError> {
    let particle = self.josa_particle(pair)?;
    let insertion = self
      .last_hangul_unit()
      .map(|unit| unit.end_byte)
      .unwrap_or(self.original.len());

    let mut result = String::with_capacity(self.original.len() + particle.len());
    result.push_str(&self.original[..insertion]);
    result.push_str(particle);
    result.push_str(&self.original[insertion..]);
    Ok(result)
  }

  fn last_hangul_unit(&self) -> Option<&CharUnit> {
    self
      .char_units
      .iter()
      .rev()
      .find(|unit| unit.hangul.is_some())
  }

  fn last_hangul_letter(&self) -> Option<&HangulLetter> {
    self
      .last_hangul_unit()
      .and_then(|unit| unit.hangul.as_ref())
  }

  fn disassemble_uncached(&self) -> String {
    if self.is_empty() {
      return String::new();
    }

    let mut result = String::with_capacity(self.char_units.len() * 3);

    for unit in &self.char_units {
      match &unit.hangul {
        Some(hangul) => hangul.append_disassembled(&mut result),
        None => result.push_str(unit.source(&self.original)),
      }
    }

    result
  }

  fn choseong_uncached(&self) -> String {
    if self.is_empty() {
      return String::new();
    }

    let mut result = String::with_capacity(self.char_units.len());

    for unit in &self.char_units {
      match &unit.hangul {
        Some(hangul) => result.push(hangul.choseong.compatibility_value),
        None => result.push_str(unit.source(&self.original)),
      }
    }

    result
  }

  fn disassemble_to_groups_uncached(&self) -> Vec<Vec<char>> {
    self
      .char_units
      .iter()
      .map(|unit| unit.as_unit(&self.original).disassembled_chars())
      .collect()
  }
}

impl Clone for Hangul {
  fn clone(&self) -> Self {
    Self {
      char_units: self.char_units.clone(),
      original: self.original.clone(),
      disassembled_cache: OnceLock::new(),
      choseong_cache: OnceLock::new(),
      groups_cache: OnceLock::new(),
    }
  }
}

impl PartialEq for Hangul {
  fn eq(&self, other: &Self) -> bool {
    self.original == other.original
  }
}

impl Eq for Hangul {}

impl fmt::Display for Hangul {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.original)
  }
}

impl fmt::Debug for Hangul {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("Hangul")
      .field("original", &self.original)
      .field("len", &self.len())
      .finish()
  }
}

#[cfg(test)]
mod tests;
