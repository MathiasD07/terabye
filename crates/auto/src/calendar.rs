//! Today's date on this Mac, and what has started since a given moment.

use std::time::{SystemTime, UNIX_EPOCH};

use scan::mac::output;

use crate::settings::Every;

const DAY: i64 = 86_400;

/// Seconds since 1970.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|age| i64::try_from(age.as_secs()).ok())
        .unwrap_or(0)
}

pub struct Today {
    /// Days since 1970, in this Mac's time.
    day: i64,
    /// The offset from universal time, in seconds.
    offset: i64,
    /// 1 on the first of the month.
    of_month: i64,
}

impl Today {
    pub fn read(now: i64) -> Self {
        let text = output("/bin/date", &["-r", &now.to_string(), "+%z %d"]);
        let (zone, of_month) = text.trim().split_once(' ').unwrap_or(("+0000", "1"));
        // "-0330": three and a half hours behind.
        let zone: i64 = zone.parse().unwrap_or(0);
        let offset = (zone / 100 * 60 + zone % 100) * 60;
        Self {
            day: (now + offset).div_euclid(DAY),
            offset,
            of_month: of_month.parse().unwrap_or(1),
        }
    }

    /// A new day, Monday or month has started since that moment. A Mac that was off that day catches up on the next one.
    pub fn is_past(&self, every: Every, moment: i64) -> bool {
        let start = match every {
            Every::Day => self.day,
            // January 1, 1970 was a Thursday.
            Every::Monday => self.day - (self.day + 3).rem_euclid(7),
            Every::Month => self.day - (self.of_month - 1),
        };
        (moment + self.offset).div_euclid(DAY) < start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wednesday, December 23, 2026, 0:30 in Paris: still Tuesday in universal time.
    const NOW: i64 = 1_797_982_200;
    const PARIS: Today = Today {
        day: 20_810,
        offset: 3600,
        of_month: 23,
    };

    #[test]
    fn each_schedule_waits_for_its_next_start() {
        let ago = |days: i64| NOW - days * DAY;
        assert_eq!((NOW + PARIS.offset) / DAY, PARIS.day);
        assert!(!PARIS.is_past(Every::Day, NOW));
        assert!(PARIS.is_past(Every::Day, NOW - 3600));
        assert!(!PARIS.is_past(Every::Monday, ago(2)));
        assert!(PARIS.is_past(Every::Monday, ago(3)));
        assert!(!PARIS.is_past(Every::Month, ago(22)));
        assert!(PARIS.is_past(Every::Month, ago(23)));
    }

    #[test]
    fn reads_the_date_of_this_mac() {
        let today = Today::read(NOW);
        assert!((22..=23).contains(&today.of_month));
        assert!(!today.is_past(Every::Month, NOW));
    }
}
