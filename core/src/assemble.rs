use crate::choseong::Choseong;
use crate::jongseong::Jongseong;
use crate::jungseong::Jungseong;

const HANGUL_BASE: u32 = 0xAC00;
const JUNGSEONG_COUNT: u32 = 21;
const JONGSEONG_COUNT: u32 = 28;

/// How to resolve a jamo that could be a compound batchim or the next syllable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AssemblePolicy {
  /// Prefer starting the next syllable (`ㄱㅏㄱㅅㅏ` → `각사`).
  #[default]
  PreferNextSyllable,
  /// Prefer a compound final (`ㄱㅏㄱㅅㅏ` → `갃ㅏ`).
  PreferCompoundFinal,
}

impl AssemblePolicy {
  pub fn parse(value: &str) -> Option<Self> {
    match value {
      "next-syllable" => Some(Self::PreferNextSyllable),
      "compound-final" => Some(Self::PreferCompoundFinal),
      _ => None,
    }
  }
}

/// Assemble compatibility jamo into syllables using [`AssemblePolicy::PreferNextSyllable`].
pub fn assemble(string: &str) -> String {
  assemble_with_policy(string, AssemblePolicy::default())
}

/// Assemble compatibility jamo into syllables with an explicit [`AssemblePolicy`].
pub fn assemble_with_policy(string: &str, policy: AssemblePolicy) -> String {
  let chars: Vec<char> = string.chars().collect();
  let mut result = String::with_capacity(string.len());
  let mut index = 0;

  while index < chars.len() {
    let Some(choseong_index) = Choseong::compatibility_index(chars[index]) else {
      result.push(chars[index]);
      index += 1;
      continue;
    };

    let Some(jungseong) = chars.get(index + 1) else {
      result.push(chars[index]);
      index += 1;
      continue;
    };
    let Some(jungseong_index) = Jungseong::compatibility_index(*jungseong) else {
      result.push(chars[index]);
      index += 1;
      continue;
    };

    let mut jongseong_index = 0;
    let mut consumed = 2;

    if let Some(&candidate) = chars.get(index + 2) {
      if let Some(candidate_index) = Jongseong::compatibility_index(candidate) {
        let second = chars.get(index + 3).copied();
        let candidate_starts_syllable = Choseong::compatibility_index(candidate).is_some()
          && second
            .map(|ch| Jungseong::compatibility_index(ch).is_some())
            .unwrap_or(false);

        if !candidate_starts_syllable {
          if let Some(second) = second {
            if let Some(complex_index) = complex_jongseong_index(candidate, second) {
              let second_starts_syllable = Choseong::compatibility_index(second).is_some()
                && chars
                  .get(index + 4)
                  .and_then(|ch| Jungseong::compatibility_index(*ch))
                  .is_some();

              if second_starts_syllable && policy == AssemblePolicy::PreferNextSyllable {
                jongseong_index = candidate_index;
                consumed = 3;
              } else {
                jongseong_index = complex_index;
                consumed = 4;
              }
            } else {
              jongseong_index = candidate_index;
              consumed = 3;
            }
          } else {
            jongseong_index = candidate_index;
            consumed = 3;
          }
        }
      }
    }

    result.push(compose_syllable(
      choseong_index,
      jungseong_index,
      jongseong_index,
    ));
    index += consumed;
  }

  result
}

fn complex_jongseong_index(first: char, second: char) -> Option<usize> {
  let compound = match (first, second) {
    ('ㄱ', 'ㅅ') => 'ㄳ',
    ('ㄴ', 'ㅈ') => 'ㄵ',
    ('ㄴ', 'ㅎ') => 'ㄶ',
    ('ㄹ', 'ㄱ') => 'ㄺ',
    ('ㄹ', 'ㅁ') => 'ㄻ',
    ('ㄹ', 'ㅂ') => 'ㄼ',
    ('ㄹ', 'ㅅ') => 'ㄽ',
    ('ㄹ', 'ㅌ') => 'ㄾ',
    ('ㄹ', 'ㅍ') => 'ㄿ',
    ('ㄹ', 'ㅎ') => 'ㅀ',
    ('ㅂ', 'ㅅ') => 'ㅄ',
    _ => return None,
  };

  Jongseong::compatibility_index(compound)
}

fn compose_syllable(choseong_index: usize, jungseong_index: usize, jongseong_index: usize) -> char {
  let code = HANGUL_BASE
    + ((choseong_index as u32 * JUNGSEONG_COUNT + jungseong_index as u32) * JONGSEONG_COUNT)
    + jongseong_index as u32;

  char::from_u32(code).expect("modern Hangul syllable index must be valid")
}

#[cfg(test)]
mod tests;
