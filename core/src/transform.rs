use crate::assemble::assemble;
use crate::hangul::{Hangul, HangulUnit};
use crate::hangul_letter::HangulLetter;
use crate::jongseong::Jongseong;

const HANGUL_BASE: u32 = 0xAC00;
const CHOSEONG_BASE: u32 = 0x1100;
const JUNGSEONG_BASE: u32 = 0x1161;
const JONGSEONG_INDEX_BASE: u32 = 0x11A7;

/// Compose conjoining choseong + jungseong (+ jongseong) clusters into complete
/// Hangul syllables. A complete syllable without a batchim also composes with a
/// directly following modern conjoining jongseong (`하` + `ᆫ` → `한`), matching
/// canonical NFC.
///
/// This is Hangul-only normalization, not general Unicode NFC. The input may mix
/// NFC syllables, NFD clusters, and other text; the output is NFC wherever a valid
/// cluster exists. Compatibility jamo (`ㅎㅏㄴ`), invalid clusters, and non-Hangul
/// characters pass through unchanged.
pub fn to_nfc(text: &str) -> String {
  let parsed = Hangul::new(text);
  let units: Vec<_> = parsed.units().collect();
  let mut result = String::with_capacity(text.len());
  let mut index = 0;

  while index < units.len() {
    let unit = &units[index];
    match unit.letter() {
      Some(letter) => {
        if letter.jongseong.is_none() {
          if let Some(jongseong) = trailing_jongseong(units.get(index + 1)) {
            result.push(compose_parts(letter, Some(jongseong)));
            index += 2;
            continue;
          }
        }
        result.push(compose_parts(letter, None));
      }
      None => result.push_str(unit.original()),
    }
    index += 1;
  }

  result
}

/// Express complete syllables and jamo clusters as conjoining jamo (`한` → `한`).
///
/// This is the closest function to canonical NFD output: compound jongseong stay
/// single conjoining codepoints (`값` → `값`). Compatibility jamo input is first
/// grouped into syllables with the default assemble policy, so `ㅎㅏㄴ` also becomes
/// `한`. Invalid jamo sequences and non-Hangul characters pass through unchanged.
pub fn to_conjoining_jamo(text: &str) -> String {
  let assembled = assemble(text);
  let parsed = Hangul::new(&assembled);
  let mut result = String::with_capacity(text.len());

  for unit in parsed.units() {
    match unit.letter() {
      Some(letter) => {
        result.push(letter.choseong.conjoining_value);
        result.push(letter.jungseong.conjoining_value);
        if let Some(ref jongseong) = letter.jongseong {
          result.push(jongseong.conjoining_value);
        }
      }
      None => result.push_str(unit.original()),
    }
  }

  result
}

/// Express complete syllables as compatibility jamo (`한` → `ㅎㅏㄴ`).
///
/// Compound jongseong split into individual jamo, matching [`Hangul::disassemble`]
/// exactly; this free function exists to make the output character set explicit.
/// Non-Hangul characters pass through unchanged.
pub fn to_compatibility_jamo(text: &str) -> String {
  Hangul::new(text).disassemble()
}

fn compose_parts(letter: &HangulLetter, trailing: Option<Jongseong>) -> char {
  let choseong_index = letter.choseong.conjoining_unicode - CHOSEONG_BASE;
  let jungseong_index = letter.jungseong.conjoining_unicode - JUNGSEONG_BASE;
  let jongseong_index = trailing
    .or(letter.jongseong)
    .map(|jongseong| jongseong.conjoining_unicode - JONGSEONG_INDEX_BASE)
    .unwrap_or(0);

  char::from_u32(HANGUL_BASE + (choseong_index * 21 + jungseong_index) * 28 + jongseong_index)
    .expect("choseong+jungseong(+jongseong) indices must form a valid syllable")
}

/// Canonical NFC composition also applies to a complete LV syllable followed by a
/// modern conjoining jongseong (`하` + `ᆫ` → `한`). The shared parser finalizes a
/// complete syllable immediately, so the trailing jongseong arrives as its own
/// passthrough unit; detect exactly that shape here without touching the parser.
fn trailing_jongseong(unit: Option<&HangulUnit<'_>>) -> Option<Jongseong> {
  let unit = unit?;
  if unit.letter().is_some() {
    return None;
  }
  let mut chars = unit.original().chars();
  let ch = chars.next()?;
  if chars.next().is_some() || !Jongseong::is_conjoining_jongseong(ch as u32) {
    return None;
  }
  Some(Jongseong::new(ch as u32))
}

#[cfg(test)]
mod tests;
