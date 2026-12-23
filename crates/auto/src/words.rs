//! The words of the notification, the only ones outside `src/i18n`: no screen is open to write them.

use scan::model::RuleName;

/// A size the way the screens write it: units of 1000, one decimal from GB up.
fn size(bytes: u64, french: bool) -> String {
    let units = if french {
        ["o", "ko", "Mo", "Go", "To"]
    } else {
        ["B", "KB", "MB", "GB", "TB"]
    };
    let (mut value, mut unit) = (bytes as f64, 0);
    while value.round() >= 1000.0 && unit < units.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    let digits = usize::from(unit >= 3 && value < 100.0);
    let number = format!("{value:.digits$}");
    let number = if french {
        number.replace('.', ",")
    } else {
        number
    };
    format!("{number}\u{a0}{}", units[unit])
}

fn name(rule: RuleName, french: bool) -> &'static str {
    match (rule, french) {
        (RuleName::Rust, true) => "builds Rust",
        (RuleName::Rust, false) => "Rust builds",
        (RuleName::Docker, _) => "Docker",
        (RuleName::Simulators, true) => "simulateurs",
        (RuleName::Simulators, false) => "simulators",
        (RuleName::Caches, true) => "caches des outils",
        (RuleName::Caches, false) => "tool caches",
        (RuleName::Sleepers, true) => "projets inchangés",
        (RuleName::Sleepers, false) => "unchanged projects",
    }
}

/// The title and the text that say what the rules gave back.
pub fn summary(freed: &[(RuleName, u64)], language: Option<&str>) -> (String, String) {
    let french = language == Some("fr");
    let total = size(freed.iter().map(|(_, bytes)| bytes).sum(), french);
    let title = if french {
        format!("{total} récupérés")
    } else {
        format!("{total} reclaimed")
    };
    let names: Vec<&str> = freed.iter().map(|(rule, _)| name(*rule, french)).collect();
    let mut text = names.join(", ");
    if let Some(first) = text.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    (title, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notification_says_how_much_and_what_in_the_language_of_the_screens() {
        let freed = [
            (RuleName::Rust, 11_400_000_000),
            (RuleName::Caches, 600_000_000),
        ];
        let say = |language| summary(&freed, language);
        assert_eq!(
            say(Some("fr")),
            (
                "12,0\u{a0}Go récupérés".into(),
                "Builds Rust, caches des outils".into()
            )
        );
        assert_eq!(
            say(None),
            (
                "12.0\u{a0}GB reclaimed".into(),
                "Rust builds, tool caches".into()
            )
        );
        assert_eq!(
            summary(&[(RuleName::Docker, 250_400_000)], Some("en")).0,
            "250\u{a0}MB reclaimed"
        );
    }
}
