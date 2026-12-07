use std::time::Duration;

use chrono::NaiveDate;
use moka::future::Cache;

const ICS_CACHE_TTL: Duration = Duration::from_mins(10);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IcsCacheKey {
  pub student_id: i64,
  pub from: NaiveDate,
  pub to: NaiveDate,
}

pub type IcsCache = Cache<IcsCacheKey, String>;

#[must_use]
pub fn new_ics_cache() -> IcsCache {
  Cache::builder().time_to_live(ICS_CACHE_TTL).build()
}
