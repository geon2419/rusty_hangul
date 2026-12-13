use std::error::Error;
use std::fmt;

/// Failed josa lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JosaError {
  /// `pair` is not a supported form such as `"을/를"`.
  InvalidPair(String),
}

impl fmt::Display for JosaError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidPair(pair) => {
        write!(formatter, "unsupported josa pair: {pair}")
      }
    }
  }
}

impl Error for JosaError {}

#[derive(Clone, Copy)]
pub(crate) enum JosaPair {
  EulReul,
  Iga,
  EunNeun,
  WaGwa,
  EuroRo,
  IeyoYeyo,
  AYa,
  InaNa,
  IranRan,
  IrangRang,
  ImyeoMyeo,
  IyaYa,
  IragoRago,
  IdeunDeun,
}

impl JosaPair {
  pub(crate) fn parse(pair: &str) -> Option<Self> {
    match pair {
      "을/를" | "를/을" => Some(Self::EulReul),
      "이/가" | "가/이" => Some(Self::Iga),
      "은/는" | "는/은" => Some(Self::EunNeun),
      "와/과" | "과/와" => Some(Self::WaGwa),
      "으로/로" | "로/으로" => Some(Self::EuroRo),
      "이에요/예요" | "예요/이에요" => Some(Self::IeyoYeyo),
      "아/야" | "야/아" => Some(Self::AYa),
      "이나/나" | "나/이나" => Some(Self::InaNa),
      "이란/란" | "란/이란" => Some(Self::IranRan),
      "이랑/랑" | "랑/이랑" => Some(Self::IrangRang),
      "이며/며" | "며/이며" => Some(Self::ImyeoMyeo),
      "이야/야" | "야/이야" => Some(Self::IyaYa),
      "이라고/라고" | "라고/이라고" => Some(Self::IragoRago),
      "이든/든" | "든/이든" => Some(Self::IdeunDeun),
      _ => None,
    }
  }

  pub(crate) fn select(self, has_batchim: bool, has_rieul_batchim: bool) -> &'static str {
    match self {
      Self::EulReul => Self::pick(has_batchim, "을", "를"),
      Self::Iga => Self::pick(has_batchim, "이", "가"),
      Self::EunNeun => Self::pick(has_batchim, "은", "는"),
      Self::WaGwa => Self::pick(has_batchim, "과", "와"),
      Self::EuroRo => {
        if has_batchim && !has_rieul_batchim {
          "으로"
        } else {
          "로"
        }
      }
      Self::IeyoYeyo => Self::pick(has_batchim, "이에요", "예요"),
      Self::AYa => Self::pick(has_batchim, "아", "야"),
      Self::InaNa => Self::pick(has_batchim, "이나", "나"),
      Self::IranRan => Self::pick(has_batchim, "이란", "란"),
      Self::IrangRang => Self::pick(has_batchim, "이랑", "랑"),
      Self::ImyeoMyeo => Self::pick(has_batchim, "이며", "며"),
      Self::IyaYa => Self::pick(has_batchim, "이야", "야"),
      Self::IragoRago => Self::pick(has_batchim, "이라고", "라고"),
      Self::IdeunDeun => Self::pick(has_batchim, "이든", "든"),
    }
  }

  fn pick(
    has_batchim: bool,
    with_batchim: &'static str,
    without_batchim: &'static str,
  ) -> &'static str {
    if has_batchim {
      with_batchim
    } else {
      without_batchim
    }
  }
}

#[cfg(test)]
mod tests;
