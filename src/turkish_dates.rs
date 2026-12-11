//! Turkish weekday names and aliases for the host's calendar tool.

/// Parse a Turkish weekday name or alias into its ISO weekday number.
pub fn iso_weekday(raw: &str) -> Option<u8> {
    let normalized = raw
        .trim()
        .replace('I', "ı")
        .replace('İ', "i")
        .to_lowercase();
    Some(match normalized.as_str() {
        "pzt" | "pazartesi" => 1,
        "sal" | "salı" | "sali" => 2,
        "çar" | "car" | "çarşamba" | "carsamba" => 3,
        "per" | "perşembe" | "persembe" => 4,
        "cum" | "cuma" => 5,
        "cmt" | "cumartesi" => 6,
        "paz" | "pazar" => 7,
        _ => return None,
    })
}

pub fn weekday_label(iso_day: u8) -> Option<&'static str> {
    let index = usize::from(iso_day.checked_sub(1)?);
    [
        "Pazartesi",
        "Salı",
        "Çarşamba",
        "Perşembe",
        "Cuma",
        "Cumartesi",
        "Pazar",
    ]
    .get(index)
    .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekday_names_round_trip() {
        for day in 1..=7 {
            assert_eq!(iso_weekday(weekday_label(day).unwrap()), Some(day));
        }
        assert_eq!(iso_weekday(" SALI "), Some(2));
        assert_eq!(iso_weekday("PERŞEMBE"), Some(4));
        assert_eq!(iso_weekday("Friday"), None);
        assert_eq!(weekday_label(0), None);
    }
}
