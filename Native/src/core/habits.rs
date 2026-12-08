//! Habits: things to do on some or all days, ticked off per day.

use super::model::Habit;
use chrono::{Datelike, Duration, NaiveDate, Utc};

impl Habit {
    /// Whether the habit is meant for this day.
    pub fn planned_on(&self, day: NaiveDate) -> bool {
        self.days_of_week.is_empty()
            || self
                .days_of_week
                .contains(&(day.weekday().num_days_from_sunday() as u8))
    }
    pub fn done_on(&self, day: NaiveDate) -> bool {
        self.done.binary_search(&day).is_ok()
    }
    /// Tick or untick a day.
    pub fn toggle(&mut self, day: NaiveDate) {
        match self.done.binary_search(&day) {
            Ok(i) => {
                self.done.remove(i);
            }
            Err(i) => self.done.insert(i, day),
        }
        self.updated_at = Utc::now();
    }
    /// Planned days in a row that were done, ending today (or yesterday
    /// while today is still open).
    pub fn streak(&self, today: NaiveDate) -> u32 {
        let mut day = today;
        if !self.done_on(today) {
            day -= Duration::days(1);
        }
        let mut count = 0;
        for _ in 0..3660 {
            if self.planned_on(day) {
                if !self.done_on(day) {
                    break;
                }
                count += 1;
            }
            day -= Duration::days(1);
        }
        count
    }
    /// Share of planned days done over the last `days` days.
    pub fn rate(&self, today: NaiveDate, days: i64) -> f32 {
        let planned: Vec<NaiveDate> = (0..days)
            .map(|i| today - Duration::days(i))
            .filter(|d| self.planned_on(*d))
            .collect();
        if planned.is_empty() {
            return 0.0;
        }
        planned.iter().filter(|d| self.done_on(**d)).count() as f32 / planned.len() as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    #[test]
    fn streaks_skip_days_off() {
        // Weekdays only; 7 December 2026 is a Monday.
        let mut h = Habit {
            days_of_week: vec![1, 2, 3, 4, 5],
            ..Habit::default()
        };
        for d in [3, 4, 7] {
            h.toggle(day(d));
        }
        assert_eq!(h.streak(day(7)), 3, "Thu, Fri, then Mon over the weekend");
        assert_eq!(h.streak(day(8)), 3, "today still open");
        h.toggle(day(7));
        assert_eq!(h.streak(day(7)), 2);
        assert!(!h.planned_on(day(6)));
        assert!((h.rate(day(4), 2) - 1.0).abs() < 0.01);
    }
}
