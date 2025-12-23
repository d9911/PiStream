//! When the program looks for a new version by itself. Never, until the user asks for it.
use super::language::Texts;
use std::time::{SystemTime, UNIX_EPOCH};

const HOUR: u64 = 60 * 60;
const DAY: u64 = 24 * HOUR;
/// Pause after a failed attempt, in seconds.
const RETRY: u64 = HOUR;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frequency {
    #[default]
    Never,
    Start,
    Daily,
    Weekly,
}

impl Frequency {
    pub const ALL: [Self; 4] = [Self::Never, Self::Start, Self::Daily, Self::Weekly];

    pub fn title(self, t: &Texts) -> &'static str {
        match self {
            Self::Never => t.never,
            Self::Start => t.every_start,
            Self::Daily => t.daily,
            Self::Weekly => t.weekly,
        }
    }
    /// The word in the settings file.
    pub fn name(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::Start => "start",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
        }
    }
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|frequency| frequency.name() == name)
    }
    /// Times are seconds since 1970. `checked` survives a restart, `attempted` does not.
    pub fn is_due(self, checked: Option<u64>, attempted: Option<u64>, now: u64) -> bool {
        // A time in the future means that the clock was changed.
        let passed =
            |since: Option<u64>, pause| since.is_none_or(|time| time > now || now - time >= pause);
        match self {
            Self::Never => false,
            Self::Start => attempted.is_none(),
            Self::Daily => passed(checked, DAY) && passed(attempted, RETRY),
            Self::Weekly => passed(checked, 7 * DAY) && passed(attempted, RETRY),
        }
    }
}

/// The time on the user's clock, in the order that reads the same in every language.
pub fn local(time: u64) -> Option<String> {
    let time = chrono::DateTime::from_timestamp(time.try_into().ok()?, 0)?;
    let time = time.with_timezone(&chrono::Local);
    Some(time.format("%Y-%m-%d %H:%M").to_string())
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 2_000_000_000;

    #[test]
    fn nothing_is_requested_until_the_user_chooses() {
        assert_eq!(Frequency::default(), Frequency::Never);
        assert!(!Frequency::Never.is_due(None, None, NOW));
        assert!(!Frequency::Never.is_due(Some(0), Some(0), NOW));
    }
    #[test]
    fn a_check_waits_for_its_day_or_week() {
        for (frequency, pause) in [(Frequency::Daily, DAY), (Frequency::Weekly, 7 * DAY)] {
            assert!(frequency.is_due(None, None, NOW));
            assert!(!frequency.is_due(Some(NOW - pause + 1), None, NOW));
            assert!(frequency.is_due(Some(NOW - pause), None, NOW));
            assert!(frequency.is_due(Some(NOW + 1), None, NOW));
        }
    }
    #[test]
    fn a_failed_attempt_is_repeated_after_a_pause() {
        assert!(!Frequency::Daily.is_due(None, Some(NOW), NOW + RETRY - 1));
        assert!(Frequency::Daily.is_due(None, Some(NOW), NOW + RETRY));
    }
    #[test]
    fn a_start_makes_one_attempt() {
        assert!(Frequency::Start.is_due(Some(NOW), None, NOW));
        assert!(!Frequency::Start.is_due(None, Some(NOW), NOW + 7 * DAY));
    }
}
