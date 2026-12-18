use crate::choseong::Choseong;
use crate::hangul::{Hangul, HangulUnit};

/// Range of a choseong / progressive search hit inside a [`Hangul`] value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoseongMatch {
  /// Inclusive start parsed-unit index.
  pub unit_start: usize,
  /// Exclusive end parsed-unit index.
  pub unit_end: usize,
  /// Inclusive start UTF-8 code unit offset in the source string.
  pub utf8_code_unit_start: usize,
  /// Exclusive end UTF-8 code unit offset in the source string.
  pub utf8_code_unit_end: usize,
  /// Inclusive start UTF-16 code unit offset in the source string's UTF-16 representation.
  pub utf16_code_unit_start: usize,
  /// Exclusive end UTF-16 code unit offset in the source string's UTF-16 representation.
  pub utf16_code_unit_end: usize,
}

pub(crate) fn find_choseong(target: &Hangul, query: &str) -> Option<ChoseongMatch> {
  let query = Hangul::new(query);
  if query.is_empty() || query.len() > target.len() {
    return None;
  }

  let query_len = query.len();
  let last_start = target.len() - query_len;

  for start in 0..=last_start {
    let matched = (0..query_len).all(|offset| {
      unit_matches(
        query.get(offset).expect("query index in range"),
        target.get(start + offset).expect("target index in range"),
      )
    });

    if matched {
      let first = target.get(start).expect("match start in range");
      let last = target
        .get(start + query_len - 1)
        .expect("match end in range");
      return Some(ChoseongMatch {
        unit_start: start,
        unit_end: start + query_len,
        utf8_code_unit_start: first.utf8_code_unit_start(),
        utf8_code_unit_end: last.utf8_code_unit_end(),
        utf16_code_unit_start: first.utf16_code_unit_start(),
        utf16_code_unit_end: last.utf16_code_unit_end(),
      });
    }
  }

  None
}

fn unit_matches(query: HangulUnit<'_>, target: HangulUnit<'_>) -> bool {
  if let (Some(query_letter), Some(target_letter)) = (query.letter(), target.letter()) {
    return is_prefix(
      &query_letter.disassembled_chars(),
      &target_letter.disassembled_chars(),
    );
  }

  if let Some(target_letter) = target.letter() {
    return query_choseong(query.original()) == Some(target_letter.choseong.compatibility_value);
  }

  query.original() == target.original()
}

fn query_choseong(text: &str) -> Option<char> {
  let mut chars = text.chars();
  let ch = chars.next()?;
  if chars.next().is_some() {
    return None;
  }

  if Choseong::compatibility_index(ch).is_some() {
    return Some(ch);
  }

  if Choseong::is_conjoining_choseong(ch as u32) {
    return Some(Choseong::new(ch as u32).compatibility_value);
  }

  None
}

fn is_prefix(query: &[char], target: &[char]) -> bool {
  query.len() <= target.len() && target.starts_with(query)
}

#[cfg(test)]
mod tests;
