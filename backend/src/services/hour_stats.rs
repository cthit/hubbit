use chrono::{DateTime, Timelike, Utc};
use chrono_tz::Europe::Stockholm;
use uuid::Uuid;

use crate::{
  error::HubbitResult,
  models::UserSession,
  repositories::user_session::UserSessionRepository,
  utils::{MAX_DATETIME, MIN_DATETIME},
};

pub struct HourStatsService {
  user_session_repo: UserSessionRepository,
}

impl HourStatsService {
  pub fn new(user_session_repo: UserSessionRepository) -> Self {
    Self { user_session_repo }
  }

  pub async fn get_for_user(&self, user_id: Uuid) -> HubbitResult<Vec<u32>> {
    let user_sessions = self
      .user_session_repo
      .get_range_for_user(*MIN_DATETIME, *MAX_DATETIME, user_id)
      .await?;

    let hour_stats = calculate_hour_stats(&user_sessions);

    Ok(hour_stats)
  }
}

/// Minutes spent per hour of the day, in Swedish time.
fn calculate_hour_stats(sessions: &[UserSession]) -> Vec<u32> {
  let mut millis_per_hour = [0; 24];

  for session in sessions {
    let mut time = session.start_time;

    // Walk through the session one clock hour at a time
    while time < session.end_time {
      // Swedish time is a whole number of hours from UTC, so the hours start at the same instants
      let next_hour =
        DateTime::<Utc>::from_timestamp((time.timestamp().div_euclid(3600) + 1) * 3600, 0)
          .expect("Session time out of range");
      let chunk_end = next_hour.min(session.end_time);
      let hour = time.with_timezone(&Stockholm).hour() as usize;

      millis_per_hour[hour] += (chunk_end - time).num_milliseconds();
      time = chunk_end;
    }
  }

  millis_per_hour
    .iter()
    .map(|millis| (millis / 60_000) as u32)
    .collect()
}
