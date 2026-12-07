use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;

use crate::models::{ExamEvent, PlanItem};
use crate::web::calendar::CalendarRenderData;

#[derive(Debug, Serialize)]
pub(crate) struct CalendarJsonResponse {
  student_id: i64,
  from: NaiveDate,
  to: NaiveDate,
  plan: Vec<CalendarPlanJsonItem>,
  exams: Vec<ExamEvent>,
}

#[derive(Debug, Serialize)]
struct CalendarPlanJsonItem {
  schedule_item_id: i64,
  starts_at: NaiveDateTime,
  ends_at: NaiveDateTime,
  subject_name: String,
  class_type: String,
  class_type_short: String,
  room_number: Option<String>,
  room_address: Option<String>,
  webinar: bool,
  instructors: Vec<String>,
  form_color: Option<String>,
}

impl From<CalendarRenderData> for CalendarJsonResponse {
  fn from(data: CalendarRenderData) -> Self {
    Self {
      student_id: data.student_id,
      from: data.from,
      to: data.to,
      plan: data.plan.into_iter().map(Into::into).collect(),
      exams: data.exams,
    }
  }
}

impl From<PlanItem> for CalendarPlanJsonItem {
  fn from(value: PlanItem) -> Self {
    Self {
      schedule_item_id: value.schedule_item_id,
      starts_at: value.starts_at,
      ends_at: value.ends_at,
      subject_name: value.subject_name,
      class_type: value.class_type,
      class_type_short: value.class_type_short,
      room_number: value.room_number,
      room_address: value.room_address,
      webinar: value.webinar,
      instructors: value.instructors.into_iter().map(|i| i.full_name).collect(),
      form_color: value.form_color,
    }
  }
}
