use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct CurrentAcademicYearResponse {
  #[serde(rename = "RokAkad")]
  pub academic_year: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TermQuery {
  pub academic_year: i32,
  pub semester_id: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamProtocolItem {
  #[serde(rename = "IDKartaEgzPoz", default)]
  pub exam_card_position_id: i64,
  #[serde(rename = "IDKartaEgz", default)]
  pub exam_card_id: i64,
  #[serde(rename = "Przedmiot", default)]
  pub subject: String,
  #[serde(rename = "SposobRozliczaniaNazwa")]
  pub settlement_method_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamProtocolIntermediateItem {
  #[serde(rename = "SposobRozliczaniaNazwa")]
  pub settlement_method_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamScheduleItem {
  #[serde(rename = "IDPublikowanaDana")]
  pub published_data_id: i64,
  #[serde(rename = "EgzPrzedmiot", default)]
  pub exam_subject: String,
  #[serde(rename = "Uwagi")]
  pub notes: Option<String>,
  #[serde(rename = "EgzData")]
  pub exam_date: NaiveDateTime,
  #[serde(rename = "GodzOd")]
  pub start_time: Option<String>,
  #[serde(rename = "GodzDo")]
  pub end_time: Option<String>,
  #[serde(rename = "Sala")]
  pub room: Option<String>,
  #[serde(rename = "Wykladowca")]
  pub lecturer: Option<String>,
  #[serde(rename = "OpisSzczegolowy")]
  pub details: Option<String>,
  #[serde(rename = "PdOdbbiorcy", default)]
  pub recipients: Vec<ExamRecipient>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamRecipient {
  #[serde(rename = "Sekcja")]
  pub section: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExamEvent {
  pub published_data_id: i64,
  pub subject: String,
  pub notes: Option<String>,
  pub location: Option<String>,
  pub lecturer: Option<String>,
  pub details: Option<String>,
  pub starts: NaiveDateTime,
  pub ends: NaiveDateTime,
  pub is_retake: bool,
}
