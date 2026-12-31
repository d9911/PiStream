//! What can be found in the digits of π: a date, any number, how often each digit appears.
//! Positions are counted from 1, starting after the point.

/// Longer numbers are not found in any amount of digits that a computer can count here.
pub const LONGEST: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotDigits,
    TooLong,
}

/// What a person looks for: the digits, and for a date its shorter forms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub digits: String,
    shorter: Vec<String>,
}

impl Wanted {
    /// Nothing typed is not a mistake: `Ok(None)`.
    pub fn parse(text: &str) -> Result<Option<Self>, Refusal> {
        let text = text.trim();
        let separator = |c: char| c.is_whitespace() || "./-,:".contains(c);
        if text.chars().any(|c| !c.is_ascii_digit() && !separator(c)) {
            return Err(Refusal::NotDigits);
        }
        let parts: Vec<&str> = text.split(separator).filter(|p| !p.is_empty()).collect();
        let digits = parts.concat();
        if digits.len() > LONGEST {
            return Err(Refusal::TooLong);
        }
        if digits.is_empty() {
            return Ok(None);
        }
        let shorter = date(&parts)
            .or_else(|| solid_date(&digits))
            .unwrap_or_default();
        Ok(Some(Self { digits, shorter }))
    }

    /// Shorter forms with their first places. A number that is not a date loses its last digits.
    pub fn others(&self, decimals: &str) -> Vec<(String, usize)> {
        if self.shorter.is_empty() {
            let shorter = (1..self.digits.len()).rev().map(|n| &self.digits[..n]);
            return shorter
                .filter_map(|part| Some((part.to_string(), decimals.find(part)? + 1)))
                .take(1)
                .collect();
        }
        self.shorter
            .iter()
            .filter_map(|part| Some((part.clone(), decimals.find(part.as_str())? + 1)))
            .collect()
    }
}

/// 31.12.1999 and 1999-12-31 can also be written as 311299 or 991231, 3112 or 1231, and 1999.
/// From 31.12.99 only 3112 is left.
fn date(parts: &[&str]) -> Option<Vec<String>> {
    if parts.len() != 3 {
        return None;
    }
    let short =
        |part: &str| part.len() <= 2 && part.parse().is_ok_and(|n: u8| (1..=31).contains(&n));
    let Some(year) = parts.iter().position(|part| part.len() == 4) else {
        let whole = short(parts[0]) && short(parts[1]) && parts[2].len() == 2;
        return whole.then(|| vec![parts[..2].concat()]);
    };
    let mut day = parts.to_vec();
    day.remove(year);
    if year == 1 || !day.iter().all(|part| short(part)) {
        return None;
    }
    let mut with_short_year = parts.to_vec();
    with_short_year[year] = &parts[year][2..];
    Some(vec![
        with_short_year.concat(),
        day.concat(),
        parts[year].into(),
    ])
}

/// Eight digits in a row that look like a date.
fn solid_date(digits: &str) -> Option<Vec<String>> {
    let century = |part: &str| matches!(part, "18" | "19" | "20");
    if digits.len() != 8 {
        return None;
    }
    if century(&digits[4..6]) {
        return date(&[&digits[..2], &digits[2..4], &digits[4..]]);
    }
    if century(&digits[..2]) {
        return date(&[&digits[..4], &digits[4..6], &digits[6..]]);
    }
    None
}

/// Every place where the number begins.
pub fn places(decimals: &str, digits: &str) -> Vec<usize> {
    let wanted = digits.as_bytes();
    let Some(first) = wanted.first() else {
        return Vec::new();
    };
    decimals
        .as_bytes()
        .windows(wanted.len())
        .enumerate()
        .filter(|(_, window)| window[0] == *first && *window == wanted)
        .map(|(index, _)| index + 1)
        .collect()
}

/// The chance to meet a number of `length` digits, if the digits of π behave like random ones.
pub fn chance(length: usize, decimals: usize) -> f64 {
    let expected = decimals as f64 / 10f64.powi(length as i32);
    1.0 - (-expected).exp()
}

/// The digits before the place, the number itself and the digits after it.
pub fn around(decimals: &str, place: usize, length: usize, margin: usize) -> [&str; 3] {
    let start = place - 1;
    let end = start + length;
    [
        &decimals[start.saturating_sub(margin)..start],
        &decimals[start..end],
        &decimals[end..(end + margin).min(decimals.len())],
    ]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub digit: u8,
    pub length: usize,
    pub place: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statistics {
    pub counts: [usize; 10],
    /// The longest row of one repeated digit; the first of equals.
    pub run: Run,
}

impl Statistics {
    pub fn of(decimals: &str) -> Self {
        let mut counts = [0; 10];
        let mut longest = Run::default();
        let mut current = Run::default();
        for (index, byte) in decimals.bytes().enumerate() {
            let digit = byte - b'0';
            counts[usize::from(digit)] += 1;
            if current.length > 0 && current.digit == digit {
                current.length += 1;
            } else {
                current = Run {
                    digit,
                    length: 1,
                    place: index + 1,
                };
            }
            if current.length > longest.length {
                longest = current;
            }
        }
        Self {
            counts,
            run: longest,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        calculation::{compute_number, Cancellation},
        Algorithm,
    };

    fn decimals() -> String {
        let algorithm = Algorithm::ChudnovskyBinarySplitting;
        compute_number(algorithm, 1000, &Cancellation::default())
            .expect("calculation")
            .decimals
    }
    fn wanted(text: &str) -> Wanted {
        Wanted::parse(text).expect("digits").expect("not empty")
    }

    #[test]
    fn known_places_are_found() {
        let pi = decimals();
        // Six nines in a row begin at the digit 762.
        assert_eq!(places(&pi, "999999"), [762]);
        assert_eq!(places(&pi, "1")[..3], [1, 3, 37]);
        assert_eq!(places(&pi, "1415"), [1]);
        assert_eq!(places("1111", "11"), [1, 2, 3]);
        assert_eq!(places("12", "123"), [0; 0]);
        assert_eq!(around(&pi, 3, 2, 4), ["14", "15", "9265"]);
        assert_eq!(around("12345", 5, 1, 9), ["1234", "5", ""]);
    }
    #[test]
    fn dates_have_shorter_forms() {
        for (text, digits, shorter) in [
            ("31.12.1999", "31121999", vec!["311299", "3112", "1999"]),
            ("1999-12-31", "19991231", vec!["991231", "1231", "1999"]),
            ("31121999", "31121999", vec!["311299", "3112", "1999"]),
            ("5/7/2001", "572001", vec!["5701", "57", "2001"]),
            ("31.12.99", "311299", vec!["3112"]),
            ("12.1999", "121999", vec![]),
            ("99 99 1999", "99991999", vec![]),
            ("12345678", "12345678", vec![]),
        ] {
            let wanted = wanted(text);
            assert_eq!(wanted.digits, digits, "{text}");
            assert_eq!(wanted.shorter, shorter, "{text}");
        }
        assert_eq!(wanted("14150").others(&decimals()), [("1415".into(), 1)]);
    }
    #[test]
    fn only_digits_are_looked_for() {
        assert_eq!(Wanted::parse(" . "), Ok(None));
        assert_eq!(Wanted::parse("12a"), Err(Refusal::NotDigits));
        assert_eq!(Wanted::parse("１２"), Err(Refusal::NotDigits));
        assert_eq!(Wanted::parse(&"1".repeat(41)), Err(Refusal::TooLong));
    }
    #[test]
    fn digits_are_counted() {
        let statistics = Statistics::of(&decimals());
        // Known numbers of the digits 0 to 9 among the first thousand.
        assert_eq!(
            statistics.counts,
            [93, 116, 103, 102, 93, 97, 94, 95, 101, 106]
        );
        let run = Run {
            digit: 9,
            length: 6,
            place: 762,
        };
        assert_eq!(statistics.run, run);
        assert_eq!(Statistics::of("").run.length, 0);
        assert!((chance(6, 1_000_000) - 0.632).abs() < 0.001);
    }
}
