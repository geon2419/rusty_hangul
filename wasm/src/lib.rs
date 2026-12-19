use hangul::Hangul;
use js_sys::Array;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = disassemble)]
pub fn disassemble(text: &str) -> String {
  Hangul::new(text).disassemble()
}

#[wasm_bindgen(js_name = disassembleToGroups)]
pub fn disassemble_to_groups(text: &str) -> Array {
  groups_to_js(Hangul::new(text).disassemble_to_groups())
}

#[wasm_bindgen(js_name = getChoseong)]
pub fn get_choseong(text: &str) -> String {
  Hangul::new(text).get_choseong()
}

#[wasm_bindgen(js_name = hasBatchim)]
pub fn has_batchim(text: &str) -> bool {
  Hangul::new(text).has_batchim()
}

#[wasm_bindgen(js_name = josa)]
pub fn josa(text: &str, pair: &str) -> Result<String, JsValue> {
  Hangul::new(text)
    .josa(pair)
    .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[wasm_bindgen(js_name = josaParticle)]
pub fn josa_particle(text: &str, pair: &str) -> Result<String, JsValue> {
  Hangul::new(text)
    .josa_particle(pair)
    .map(str::to_string)
    .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[wasm_bindgen(js_name = hangulLen)]
pub fn hangul_len(text: &str) -> usize {
  Hangul::new(text).len()
}

#[wasm_bindgen(js_name = unitAt)]
pub fn unit_at(text: &str, index: usize) -> Option<HangulCharUnit> {
  Hangul::new(text).get(index).map(unit_to_js)
}

#[wasm_bindgen(js_name = assemble)]
pub fn assemble(text: &str, policy: Option<String>) -> Result<String, JsValue> {
  let policy = match policy.as_deref() {
    Some(value) => hangul::AssemblePolicy::parse(value).ok_or_else(|| {
      JsValue::from_str("invalid assemble policy; expected \"next-syllable\" or \"compound-final\"")
    })?,
    None => hangul::AssemblePolicy::default(),
  };

  Ok(hangul::assemble_with_policy(text, policy))
}

#[wasm_bindgen(js_name = containsChoseong)]
pub fn contains_choseong(text: &str, query: &str) -> bool {
  Hangul::new(text).contains_choseong(query)
}

#[wasm_bindgen(js_name = findChoseong)]
pub fn find_choseong(text: &str, query: &str) -> Option<JsChoseongMatch> {
  Hangul::new(text).find_choseong(query).map(match_to_js)
}

/// All matching spans as a JavaScript array of `ChoseongMatch` objects.
///
/// Each element owns WASM memory; callers must `free()` every element when done.
#[wasm_bindgen(js_name = findChoseongAll)]
pub fn find_choseong_all(text: &str, query: &str) -> Array {
  let result = Array::new();
  for found in find_choseong_all_vec(text, query) {
    result.push(&JsValue::from(found));
  }
  result
}

fn find_choseong_all_vec(text: &str, query: &str) -> Vec<JsChoseongMatch> {
  Hangul::new(text)
    .find_choseong_all(query)
    .into_iter()
    .map(match_to_js)
    .collect()
}

#[wasm_bindgen(js_name = toNfc)]
pub fn to_nfc(text: &str) -> String {
  hangul::to_nfc(text)
}

#[wasm_bindgen(js_name = toConjoiningJamo)]
pub fn to_conjoining_jamo(text: &str) -> String {
  hangul::to_conjoining_jamo(text)
}

#[wasm_bindgen(js_name = toCompatibilityJamo)]
pub fn to_compatibility_jamo(text: &str) -> String {
  hangul::to_compatibility_jamo(text)
}

#[wasm_bindgen(js_name = ChoseongMatch)]
pub struct JsChoseongMatch {
  #[wasm_bindgen(js_name = unitStart)]
  pub unit_start: usize,
  #[wasm_bindgen(js_name = unitEnd)]
  pub unit_end: usize,
  #[wasm_bindgen(js_name = utf8CodeUnitStart)]
  pub utf8_code_unit_start: usize,
  #[wasm_bindgen(js_name = utf8CodeUnitEnd)]
  pub utf8_code_unit_end: usize,
  #[wasm_bindgen(js_name = utf16CodeUnitStart)]
  pub utf16_code_unit_start: usize,
  #[wasm_bindgen(js_name = utf16CodeUnitEnd)]
  pub utf16_code_unit_end: usize,
}

fn match_to_js(found: hangul::ChoseongMatch) -> JsChoseongMatch {
  JsChoseongMatch {
    unit_start: found.unit_start,
    unit_end: found.unit_end,
    utf8_code_unit_start: found.utf8_code_unit_start,
    utf8_code_unit_end: found.utf8_code_unit_end,
    utf16_code_unit_start: found.utf16_code_unit_start,
    utf16_code_unit_end: found.utf16_code_unit_end,
  }
}

#[wasm_bindgen(getter_with_clone)]
pub struct HangulCharUnit {
  pub original: String,
  #[wasm_bindgen(js_name = isHangul)]
  pub is_hangul: bool,
  pub choseong: Option<String>,
  pub jungseong: Option<String>,
  pub jongseong: Option<String>,
  #[wasm_bindgen(js_name = utf8CodeUnitStart)]
  pub utf8_code_unit_start: usize,
  #[wasm_bindgen(js_name = utf8CodeUnitEnd)]
  pub utf8_code_unit_end: usize,
  #[wasm_bindgen(js_name = utf16CodeUnitStart)]
  pub utf16_code_unit_start: usize,
  #[wasm_bindgen(js_name = utf16CodeUnitEnd)]
  pub utf16_code_unit_end: usize,
}

fn unit_to_js(unit: hangul::HangulUnit<'_>) -> HangulCharUnit {
  let utf8_code_unit_start = unit.utf8_code_unit_start();
  let utf8_code_unit_end = unit.utf8_code_unit_end();
  let utf16_code_unit_start = unit.utf16_code_unit_start();
  let utf16_code_unit_end = unit.utf16_code_unit_end();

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

fn groups_to_js(groups: Vec<Vec<char>>) -> Array {
  let result = Array::new();

  for group in groups {
    let inner = Array::new();
    for ch in group {
      inner.push(&JsValue::from_str(&ch.to_string()));
    }
    result.push(&inner);
  }

  result
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn wasm_surface_smoke() {
    assert_eq!(disassemble("가A값"), "ㄱㅏAㄱㅏㅂㅅ");
    assert_eq!(get_choseong("가A값"), "ㄱAㄱ");
    assert!(has_batchim("값!"));
    assert_eq!(josa("값!", "을/를").unwrap(), "값을!");
    assert_eq!(josa_particle("사과", "을/를").unwrap(), "를");
    assert_eq!(hangul_len("가A값"), 3);
    let first = unit_at("가A값", 0).unwrap();
    assert!(first.is_hangul);
    assert_eq!(first.original, "가");
    assert_eq!(
      (first.utf8_code_unit_start, first.utf8_code_unit_end),
      (0, 3)
    );
    assert_eq!(
      (first.utf16_code_unit_start, first.utf16_code_unit_end),
      (0, 1)
    );
    assert_eq!(
      unit_at("\u{1100}\u{1161}\u{11AB}", 0).unwrap().original,
      "\u{1100}\u{1161}\u{11AB}"
    );
    assert!(!unit_at("ㄱ", 0).unwrap().is_hangul);
    assert!(unit_at("가A값", 3).is_none());
    assert_eq!(assemble("ㄱㅏㄱㅅㅏ", None).unwrap(), "각사");
    assert_eq!(to_nfc("\u{1112}\u{1161}\u{11AB}"), "한");
    assert_eq!(to_conjoining_jamo("한"), "\u{1112}\u{1161}\u{11AB}");
    assert_eq!(to_compatibility_jamo("값"), "ㄱㅏㅂㅅ");
    assert!(contains_choseong("한글", "ㅎㄱ"));
    let found = find_choseong("한글", "한ㄱ").unwrap();
    assert_eq!((found.unit_start, found.unit_end), (0, 2));
    assert_eq!(
      (found.utf8_code_unit_start, found.utf8_code_unit_end),
      (0, 6)
    );
    assert_eq!(
      (found.utf16_code_unit_start, found.utf16_code_unit_end),
      (0, 2)
    );

    let all = find_choseong_all_vec("가가가", "ㄱㄱ");
    assert_eq!(all.len(), 2);
    assert_eq!((all[0].unit_start, all[0].unit_end), (0, 2));
    assert_eq!((all[1].unit_start, all[1].unit_end), (1, 3));
    assert!(find_choseong_all_vec("가가가", "ㄴ").is_empty());
  }

  #[cfg(target_arch = "wasm32")]
  #[wasm_bindgen_test::wasm_bindgen_test]
  fn wasm_runtime_js_shape() {
    use wasm_bindgen::JsCast;

    wasm_surface_smoke();
    assert_eq!(
      assemble("ㄱㅏㄱㅅㅏ", Some("compound-final".to_string())).unwrap(),
      "갃ㅏ"
    );
    assert!(assemble("ㄱㅏ", Some("unknown".to_string())).is_err());

    let expected = hangul::Hangul::new("가A!").disassemble_to_groups();
    let js_groups = disassemble_to_groups("가A!");
    assert_eq!(js_groups.length() as usize, expected.len());
    for (index, group) in expected.iter().enumerate() {
      let inner = js_groups
        .get(index as u32)
        .dyn_into::<Array>()
        .expect("group should be an array");
      assert_eq!(inner.length() as usize, group.len());
    }

    let unit = JsValue::from(unit_at("가", 0).unwrap());
    let camel = js_sys::Reflect::get(&unit, &JsValue::from_str("isHangul")).unwrap();
    let snake = js_sys::Reflect::get(&unit, &JsValue::from_str("is_hangul")).unwrap();
    assert_eq!(camel.as_bool(), Some(true));
    assert!(snake.is_undefined());
    assert_eq!(
      js_sys::Reflect::get(&unit, &JsValue::from_str("utf16CodeUnitStart"))
        .unwrap()
        .as_f64(),
      Some(0.0)
    );
    assert_eq!(
      js_sys::Reflect::get(&unit, &JsValue::from_str("utf16CodeUnitEnd"))
        .unwrap()
        .as_f64(),
      Some(1.0)
    );

    let matches = find_choseong_all("가가가", "ㄱㄱ");
    assert_eq!(matches.length(), 2);
    let first = matches.get(0);
    assert_eq!(
      js_sys::Reflect::get(&first, &JsValue::from_str("unitStart"))
        .unwrap()
        .as_f64(),
      Some(0.0)
    );
    assert_eq!(
      js_sys::Reflect::get(&first, &JsValue::from_str("utf16CodeUnitEnd"))
        .unwrap()
        .as_f64(),
      Some(2.0)
    );
    assert!(js_sys::Reflect::get(&first, &JsValue::from_str("free"))
      .unwrap()
      .is_function());
  }
}
