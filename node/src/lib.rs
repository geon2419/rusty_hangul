#![deny(clippy::all)]

#[macro_use]
extern crate napi_derive;

#[napi]
pub struct HangulCharUnit {
  original: String,
  is_hangul: bool,
  choseong: Option<String>,
  jungseong: Option<String>,
  jongseong: Option<String>,
  utf8_code_unit_start: u32,
  utf8_code_unit_end: u32,
  utf16_code_unit_start: u32,
  utf16_code_unit_end: u32,
}

#[napi]
impl HangulCharUnit {
  #[napi(getter)]
  pub fn original(&self) -> String {
    self.original.clone()
  }

  #[napi(getter)]
  pub fn is_hangul(&self) -> bool {
    self.is_hangul
  }

  #[napi(getter)]
  pub fn choseong(&self) -> Option<String> {
    self.choseong.clone()
  }

  #[napi(getter)]
  pub fn jungseong(&self) -> Option<String> {
    self.jungseong.clone()
  }

  #[napi(getter)]
  pub fn jongseong(&self) -> Option<String> {
    self.jongseong.clone()
  }

  #[napi(getter)]
  pub fn utf8_code_unit_start(&self) -> u32 {
    self.utf8_code_unit_start
  }

  #[napi(getter)]
  pub fn utf8_code_unit_end(&self) -> u32 {
    self.utf8_code_unit_end
  }

  #[napi(getter)]
  pub fn utf16_code_unit_start(&self) -> u32 {
    self.utf16_code_unit_start
  }

  #[napi(getter)]
  pub fn utf16_code_unit_end(&self) -> u32 {
    self.utf16_code_unit_end
  }
}

#[napi(js_name = "ChoseongMatch")]
pub struct ChoseongMatchJs {
  unit_start: u32,
  unit_end: u32,
  utf8_code_unit_start: u32,
  utf8_code_unit_end: u32,
  utf16_code_unit_start: u32,
  utf16_code_unit_end: u32,
}

#[napi]
impl ChoseongMatchJs {
  #[napi(getter)]
  pub fn unit_start(&self) -> u32 {
    self.unit_start
  }

  #[napi(getter)]
  pub fn unit_end(&self) -> u32 {
    self.unit_end
  }

  #[napi(getter)]
  pub fn utf8_code_unit_start(&self) -> u32 {
    self.utf8_code_unit_start
  }

  #[napi(getter)]
  pub fn utf8_code_unit_end(&self) -> u32 {
    self.utf8_code_unit_end
  }

  #[napi(getter)]
  pub fn utf16_code_unit_start(&self) -> u32 {
    self.utf16_code_unit_start
  }

  #[napi(getter)]
  pub fn utf16_code_unit_end(&self) -> u32 {
    self.utf16_code_unit_end
  }
}

#[napi]
pub struct Hangul {
  hangul: hangul::Hangul,
}

#[napi]
impl Hangul {
  #[napi(constructor)]
  pub fn new(text: String) -> Self {
    Self {
      hangul: hangul::Hangul::new(&text),
    }
  }

  #[napi(getter)]
  pub fn length(&self) -> u32 {
    self.hangul.len() as u32
  }

  #[napi]
  pub fn get(&self, index: u32) -> Option<HangulCharUnit> {
    self.hangul.get(index as usize).map(unit_to_js)
  }

  #[napi]
  pub fn disassemble(&self) -> String {
    self.hangul.disassemble()
  }

  #[napi]
  pub fn disassemble_to_groups(&self) -> Vec<Vec<String>> {
    groups_to_js(self.hangul.disassemble_to_groups())
  }

  #[napi]
  pub fn get_choseong(&self) -> String {
    self.hangul.get_choseong()
  }

  #[napi]
  pub fn has_batchim(&self) -> bool {
    self.hangul.has_batchim()
  }

  #[napi]
  pub fn josa(&self, pair: String) -> napi::Result<String> {
    self
      .hangul
      .josa(&pair)
      .map_err(|error| napi::Error::from_reason(error.to_string()))
  }

  #[napi]
  pub fn josa_particle(&self, pair: String) -> napi::Result<String> {
    self
      .hangul
      .josa_particle(&pair)
      .map(str::to_string)
      .map_err(|error| napi::Error::from_reason(error.to_string()))
  }

  #[napi]
  pub fn contains_choseong(&self, query: String) -> bool {
    self.hangul.contains_choseong(&query)
  }

  #[napi]
  pub fn find_choseong(&self, query: String) -> Option<ChoseongMatchJs> {
    self.hangul.find_choseong(&query).map(match_to_js)
  }

  #[napi]
  pub fn find_choseong_all(&self, query: String) -> Vec<ChoseongMatchJs> {
    self
      .hangul
      .find_choseong_all(&query)
      .into_iter()
      .map(match_to_js)
      .collect()
  }
}

#[napi(string_enum = "kebab-case")]
pub enum AssemblePolicy {
  #[napi(value = "next-syllable")]
  PreferNextSyllable,
  #[napi(value = "compound-final")]
  PreferCompoundFinal,
}

#[napi]
pub fn assemble(text: String, policy: Option<AssemblePolicy>) -> napi::Result<String> {
  let policy = match policy {
    Some(AssemblePolicy::PreferCompoundFinal) => hangul::AssemblePolicy::PreferCompoundFinal,
    Some(AssemblePolicy::PreferNextSyllable) | None => hangul::AssemblePolicy::PreferNextSyllable,
  };

  Ok(hangul::assemble_with_policy(&text, policy))
}

#[napi(js_name = "toNfc")]
pub fn to_nfc(text: String) -> String {
  hangul::to_nfc(&text)
}

#[napi(js_name = "toConjoiningJamo")]
pub fn to_conjoining_jamo(text: String) -> String {
  hangul::to_conjoining_jamo(&text)
}

#[napi(js_name = "toCompatibilityJamo")]
pub fn to_compatibility_jamo(text: String) -> String {
  hangul::to_compatibility_jamo(&text)
}

fn unit_to_js(unit: hangul::HangulUnit<'_>) -> HangulCharUnit {
  let utf8_code_unit_start = unit.utf8_code_unit_start() as u32;
  let utf8_code_unit_end = unit.utf8_code_unit_end() as u32;
  let utf16_code_unit_start = unit.utf16_code_unit_start() as u32;
  let utf16_code_unit_end = unit.utf16_code_unit_end() as u32;

  match unit.letter() {
    Some(letter) => HangulCharUnit {
      original: unit.original().to_string(),
      is_hangul: true,
      choseong: Some(letter.choseong.compatibility_value.to_string()),
      jungseong: Some(letter.jungseong.compatibility_value.to_string()),
      jongseong: letter
        .jongseong
        .as_ref()
        .map(|jongseong| jongseong.compatibility_value.to_string()),
      utf8_code_unit_start,
      utf8_code_unit_end,
      utf16_code_unit_start,
      utf16_code_unit_end,
    },
    None => HangulCharUnit {
      original: unit.original().to_string(),
      is_hangul: false,
      choseong: None,
      jungseong: None,
      jongseong: None,
      utf8_code_unit_start,
      utf8_code_unit_end,
      utf16_code_unit_start,
      utf16_code_unit_end,
    },
  }
}

fn groups_to_js(groups: Vec<Vec<char>>) -> Vec<Vec<String>> {
  groups
    .into_iter()
    .map(|group| group.into_iter().map(String::from).collect())
    .collect()
}

fn match_to_js(found: hangul::ChoseongMatch) -> ChoseongMatchJs {
  ChoseongMatchJs {
    unit_start: found.unit_start as u32,
    unit_end: found.unit_end as u32,
    utf8_code_unit_start: found.utf8_code_unit_start as u32,
    utf8_code_unit_end: found.utf8_code_unit_end as u32,
    utf16_code_unit_start: found.utf16_code_unit_start as u32,
    utf16_code_unit_end: found.utf16_code_unit_end as u32,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn napi_surface_smoke() {
    let hangul = Hangul::new("가A값!".to_string());
    assert_eq!(hangul.length(), 4);
    assert_eq!(hangul.disassemble(), "ㄱㅏAㄱㅏㅂㅅ!");
    assert_eq!(hangul.get_choseong(), "ㄱAㄱ!");
    assert!(hangul.has_batchim());
    assert_eq!(hangul.josa("을/를".to_string()).unwrap(), "가A값을!");
    assert_eq!(hangul.josa_particle("을/를".to_string()).unwrap(), "을");
    assert!(hangul.contains_choseong("ㄱ".to_string()));
    let found = hangul.find_choseong("ㄱA".to_string()).unwrap();
    assert_eq!((found.unit_start(), found.unit_end()), (0, 2));
    assert_eq!(
      (found.utf8_code_unit_start(), found.utf8_code_unit_end()),
      (0, 4)
    );
    assert_eq!(
      (found.utf16_code_unit_start(), found.utf16_code_unit_end()),
      (0, 2)
    );

    let repeated = Hangul::new("가가가".to_string());
    let all = repeated.find_choseong_all("ㄱㄱ".to_string());
    assert_eq!(all.len(), 2);
    assert_eq!((all[0].unit_start(), all[0].unit_end()), (0, 2));
    assert_eq!((all[1].unit_start(), all[1].unit_end()), (1, 3));
    assert!(repeated.find_choseong_all("ㄴ".to_string()).is_empty());

    let first = hangul.get(0).unwrap();
    assert!(first.is_hangul());
    assert_eq!(first.original(), "가");
    assert_eq!(first.choseong().as_deref(), Some("ㄱ"));
    assert_eq!(
      (first.utf8_code_unit_start(), first.utf8_code_unit_end()),
      (0, 3)
    );
    assert_eq!(
      (first.utf16_code_unit_start(), first.utf16_code_unit_end()),
      (0, 1)
    );
    let nfd = Hangul::new("\u{1100}\u{1161}\u{11AB}".to_string());
    assert_eq!(nfd.length(), 1);
    let nfd_unit = nfd.get(0).unwrap();
    assert_eq!(nfd_unit.original(), "\u{1100}\u{1161}\u{11AB}");
    assert_eq!(
      (
        nfd_unit.utf8_code_unit_start(),
        nfd_unit.utf8_code_unit_end()
      ),
      (0, 9)
    );
    assert_eq!(
      (
        nfd_unit.utf16_code_unit_start(),
        nfd_unit.utf16_code_unit_end()
      ),
      (0, 3)
    );
    assert!(hangul.get(4).is_none());
    assert_eq!(
      hangul.disassemble_to_groups(),
      vec![
        vec!["ㄱ".to_string(), "ㅏ".to_string()],
        vec!["A".to_string()],
        vec![
          "ㄱ".to_string(),
          "ㅏ".to_string(),
          "ㅂ".to_string(),
          "ㅅ".to_string()
        ],
        vec!["!".to_string()]
      ]
    );

    assert_eq!(assemble("ㄱㅏㅂㅅ".to_string(), None).unwrap(), "값");
    assert_eq!(
      assemble(
        "ㄱㅏㄱㅅㅏ".to_string(),
        Some(AssemblePolicy::PreferCompoundFinal)
      )
      .unwrap(),
      "갃ㅏ"
    );
    assert!(Hangul::new("사과".to_string())
      .josa("을".to_string())
      .is_err());

    assert_eq!(to_nfc("\u{1112}\u{1161}\u{11AB}".to_string()), "한");
    assert_eq!(
      to_conjoining_jamo("한".to_string()),
      "\u{1112}\u{1161}\u{11AB}"
    );
    assert_eq!(to_compatibility_jamo("값".to_string()), "ㄱㅏㅂㅅ");
  }
}
