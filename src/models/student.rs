use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct StudentData {
  #[serde(rename = "IDStudent")]
  pub student_id: i64,
  #[serde(rename = "IndeksID", alias = "IDIndeks")]
  pub index_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StudentIndex {
  #[serde(rename = "IDIndeks")]
  pub index_id: i64,
  #[serde(rename = "StatusSymbol")]
  pub status_symbol: Option<String>,
  #[serde(rename = "Rok")]
  pub year: Option<i32>,
  #[serde(rename = "Semestr")]
  pub semester: Option<i32>,
  #[serde(rename = "SekcjaNazwa")]
  pub section_name: Option<String>,
}
