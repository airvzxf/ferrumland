//! The remaining time shown on buffs (#52).

/// The largest unit that fits: seconds, then minutes, then hours and minutes.
pub fn format_remaining(secs: f64) -> String {
    let secs = secs.max(0.0).round() as u64;
    match secs {
        0..60 => format!("{secs}s"),
        60..3600 => format!("{}m", secs / 60),
        _ => format!("{}h {}m", secs / 3600, secs % 3600 / 60),
    }
}

#[cfg(test)]
mod tests {
    use super::format_remaining;

    #[test]
    fn remaining_time_uses_the_largest_unit() {
        for (secs, text) in [
            (-0.4, "0s"),
            (45.2, "45s"),
            (59.6, "1m"),
            (2280.0, "38m"),
            (3599.0, "59m"),
            (3600.0, "1h 0m"),
            (45480.0, "12h 38m"),
        ] {
            assert_eq!(format_remaining(secs), text);
        }
    }
}
