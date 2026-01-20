//! Checked, cancellable implementations shared by the desktop and CLI adapters.
use crate::{Algorithm, Digits, Precision};
use rug::{ops::Pow, Float, Integer};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

pub const DESKTOP_MAX_DIGITS: usize = 10_000_000;
/// Machin's formula and the direct series need hours for more.
const SLOW_MAX_DIGITS: usize = 1_000_000;
/// Digits computed only to round the last visible one.
const GUARD: usize = 10;
/// Shares of the time that a long computation spends on the sum and on the division;
/// the rest goes into writing the number down in decimal digits.
const SUM_SHARE: f64 = 0.62;
const DIVISION_SHARE: f64 = 0.80;
/// Smaller parts of the sum are faster on one core.
const PARALLEL_TERMS: usize = 2_000;

/// What went wrong. The window translates it; the console version prints it in Russian.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Stopped,
    NotANumber,
    OutOfRange,
    TooLarge,
    ConsoleOnly,
    NoResult,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Stopped => "Вычисление остановлено",
            Self::NotANumber => "Введите целое число знаков, например 1000",
            Self::OutOfRange => "Выберите от 1 до 10 000 000 знаков после запятой",
            Self::TooLarge => "Слишком большое количество знаков или нулевая точность",
            Self::ConsoleOnly => "Этот режим доступен в консольной версии",
            Self::NoResult => "Не удалось получить корректный результат π",
        })
    }
}

impl From<Problem> for String {
    fn from(problem: Problem) -> Self {
        problem.to_string()
    }
}

/// The connection between a computation and the one who waits for it.
#[derive(Default)]
pub struct Cancellation {
    cancelled: AtomicBool,
    /// Finished part of the work, in millionths.
    progress: AtomicU32,
}

impl Cancellation {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
    /// From 0 to 1, an estimate.
    pub fn progress(&self) -> f64 {
        f64::from(self.progress.load(Ordering::Relaxed)) / 1e6
    }
    fn advance(&self, part: f64) {
        let part = (part.clamp(0.0, 1.0) * 1e6) as u32;
        self.progress.fetch_max(part, Ordering::Relaxed);
    }
    fn check(&self) -> Result<(), Problem> {
        if self.is_cancelled() {
            Err(Problem::Stopped)
        } else {
            Ok(())
        }
    }
}

/// How many digits the window lets this algorithm compute.
pub fn desktop_limit(algorithm: Algorithm) -> usize {
    match algorithm {
        Algorithm::ChudnovskyNaive | Algorithm::MachinFormula => SLOW_MAX_DIGITS,
        _ => DESKTOP_MAX_DIGITS.min(algorithm.max_digits()),
    }
}

pub fn parse_digits(input: &str, limit: usize) -> Result<usize, Problem> {
    let compact: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_')
        .collect();
    let digits: usize = compact.parse().map_err(|_| Problem::NotANumber)?;
    if !(1..=limit).contains(&digits) {
        return Err(Problem::OutOfRange);
    }
    Ok(digits)
}

/// π for the window.
#[derive(Debug)]
pub struct Number {
    /// With the point; the last digit is rounded.
    pub rounded: String,
    /// The digits after the point as they are in π, without rounding.
    pub decimals: String,
}

pub fn compute_number(
    algorithm: Algorithm,
    digits: usize,
    cancel: &Cancellation,
) -> Result<Number, Problem> {
    let wanted = Digits::new(digits + GUARD).map_err(|_| Problem::OutOfRange)?;
    let bits = Precision::from_digits(wanted).bits();
    let text =
        value(algorithm, digits, bits, cancel)?.to_string_radix(10, Some(digits + GUARD + 1));
    cancel.advance(1.0);
    cancel.check()?;
    let (kept, rest) = text.split_at(2 + digits);
    Ok(Number {
        rounded: round(kept, rest),
        decimals: kept[2..].to_string(),
    })
}

/// `kept` is a number like 3.14, `rest` are the digits after it.
fn round(kept: &str, rest: &str) -> String {
    let mut digits = kept.as_bytes().to_vec();
    if rest.as_bytes().first().is_some_and(|next| *next >= b'5') {
        for digit in digits.iter_mut().rev().filter(|digit| **digit != b'.') {
            if *digit < b'9' {
                *digit += 1;
                break;
            }
            *digit = b'0';
        }
    }
    digits.into_iter().map(char::from).collect()
}

pub fn compute(
    algorithm: Algorithm,
    digits: usize,
    precision: Precision,
    cancel: &Cancellation,
) -> Result<String, Problem> {
    let pi = value(algorithm, digits, precision.bits(), cancel)?;
    Ok(pi.to_string_radix(10, Some(digits + 1)))
}

fn value(
    algorithm: Algorithm,
    digits: usize,
    bits: u32,
    cancel: &Cancellation,
) -> Result<Float, Problem> {
    cancel.check()?;
    if digits == 0 || !algorithm.can_handle_digits(digits) || digits > 1_000_000_000 {
        return Err(Problem::TooLarge);
    }
    let pi = match algorithm {
        Algorithm::ChudnovskyBinarySplitting => binary(digits, bits, cancel)?,
        Algorithm::ChudnovskyNaive => series(digits, bits, cancel)?,
        Algorithm::MachinFormula => machin(digits, bits, cancel)?,
        Algorithm::BorweinQuadratic => agm(digits, bits, cancel)?,
        _ => return Err(Problem::ConsoleOnly),
    };
    cancel.check()?;
    if !pi.is_finite() || pi <= 3 || pi >= 4 {
        return Err(Problem::NoResult);
    }
    cancel.advance(DIVISION_SHARE);
    Ok(pi)
}

pub fn compute_default(
    algorithm: Algorithm,
    digits: usize,
    cancel: &Cancellation,
) -> Result<String, Problem> {
    let digits = Digits::new(digits).map_err(|_| Problem::OutOfRange)?;
    compute(
        algorithm,
        digits.value(),
        Precision::from_digits(digits),
        cancel,
    )
}

/// Exact leaf shared by all Chudnovsky binary-splitting adapters.
pub(crate) fn chudnovsky_term(index: usize) -> (Integer, Integer, Integer) {
    if index == 0 {
        return (
            Integer::from(1),
            Integer::from(1),
            Integer::from(13_591_409),
        );
    }
    let k = Integer::from(index);
    let p: Integer =
        (Integer::from(&k * 6) - 5) * (Integer::from(&k * 2) - 1) * (Integer::from(&k * 6) - 1);
    let q = k.clone().pow(3) * Integer::from(10_939_058_860_032_000_u64);
    let mut t: Integer = p.clone() * (Integer::from(545_140_134) * &k + 13_591_409);
    if index % 2 == 1 {
        t = -t;
    }
    (p, q, t)
}

/// The sum of the series as a tree: its halves are counted at the same time on several cores.
struct Tree<'a> {
    cancel: &'a Cancellation,
    done: AtomicU64,
    whole: f64,
}

impl Tree<'_> {
    /// Long numbers are multiplied slower, so the work of a node grows a little faster than its size.
    fn work(terms: usize) -> u64 {
        terms as u64 * u64::from(terms.max(2).ilog2())
    }
    /// Returns P, Q and T of the terms from `a` to `b`. At the end of the series nobody needs P.
    fn split(
        &self,
        a: usize,
        b: usize,
        last: bool,
    ) -> Result<(Integer, Integer, Integer), Problem> {
        self.cancel.check()?;
        let terms = b - a;
        if terms == 1 {
            return Ok(chudnovsky_term(a));
        }
        let middle = a + terms / 2;
        let product = |x: &Integer, y: &Integer| Integer::from(x * y);
        let result = if terms < PARALLEL_TERMS {
            let (p1, q1, t1) = self.split(a, middle, false)?;
            let (p2, q2, t2) = self.split(middle, b, last)?;
            let t = product(&t1, &q2) + product(&p1, &t2);
            (if last { p1 } else { p1 * p2 }, q1 * q2, t)
        } else {
            let (left, right) = rayon::join(
                || self.split(a, middle, false),
                || self.split(middle, b, last),
            );
            let ((p1, q1, t1), (p2, q2, t2)) = (left?, right?);
            let ((x, y), (p, q)) = rayon::join(
                || rayon::join(|| product(&t1, &q2), || product(&p1, &t2)),
                || {
                    rayon::join(
                        || {
                            if last {
                                Integer::new()
                            } else {
                                product(&p1, &p2)
                            }
                        },
                        || product(&q1, &q2),
                    )
                },
            );
            (p, q, x + y)
        };
        if terms >= 64 {
            let work = Self::work(terms);
            let done = self.done.fetch_add(work, Ordering::Relaxed) + work;
            self.cancel.advance(done as f64 / self.whole * SUM_SHARE);
        }
        Ok(result)
    }
}

fn binary(digits: usize, bits: u32, cancel: &Cancellation) -> Result<Float, Problem> {
    let terms = digits / 14 + 3;
    let levels = f64::from(terms.max(2).ilog2());
    let tree = Tree {
        cancel,
        done: AtomicU64::new(0),
        whole: terms as f64 * levels * (levels + 1.0) / 2.0,
    };
    let (_, q, t) = tree.split(0, terms, true)?;
    cancel.advance(SUM_SHARE);
    cancel.check()?;
    let (root, quotient) = rayon::join(
        || Float::with_val(bits, 10_005).sqrt(),
        || Float::with_val(bits, q) / Float::with_val(bits, t),
    );
    Ok(root * quotient * 426_880)
}

fn series(digits: usize, bits: u32, cancel: &Cancellation) -> Result<Float, Problem> {
    let mut sum = Float::with_val(bits, 0);
    let mut numerator = Integer::from(1);
    let mut denominator = Integer::from(1);
    let mut power = Integer::from(1);
    let base = Integer::from(640_320).pow(3);
    let terms = digits / 14 + 3;
    for k in 0..terms {
        cancel.check()?;
        cancel.advance(k as f64 / terms as f64 * DIVISION_SHARE);
        let coefficient = Integer::from(k) * 545_140_134 + 13_591_409;
        let mut term = Float::with_val(bits, &numerator) * Float::with_val(bits, coefficient);
        term /= Float::with_val(bits, Integer::from(&denominator * &power));
        if k % 2 == 0 {
            sum += term;
        } else {
            sum -= term;
        }
        let next = k + 1;
        for i in 0..6 {
            numerator *= 6 * next - 5 + i;
        }
        denominator *= Integer::from(3 * next - 2)
            * Integer::from(3 * next - 1)
            * Integer::from(3 * next)
            * Integer::from(next).pow(3);
        power *= &base;
    }
    Ok(Float::with_val(bits, 426_880) * Float::with_val(bits, 10_005).sqrt() / sum)
}

fn machin(digits: usize, bits: u32, cancel: &Cancellation) -> Result<Float, Problem> {
    fn arctan(
        divisor: u32,
        digits: usize,
        bits: u32,
        cancel: &Cancellation,
        part: impl Fn(f64) -> f64,
    ) -> Result<Float, Problem> {
        let terms = digits as f64 / f64::from(divisor * divisor).log10();
        let x = Float::with_val(bits, 1) / divisor;
        let square = Float::with_val(bits, &x * &x);
        let mut power = x;
        let mut sum = Float::with_val(bits, 0);
        let threshold = Float::with_val(bits, 1) >> (bits.saturating_sub(16) as i32);
        for n in 0..(digits + 50) {
            cancel.check()?;
            cancel.advance(part((n as f64 / terms).min(1.0)) * DIVISION_SHARE);
            let term = Float::with_val(bits, &power) / (2 * n + 1);
            if n % 2 == 0 {
                sum += &term;
            } else {
                sum -= &term;
            }
            if term < threshold {
                break;
            }
            power *= &square;
        }
        Ok(sum)
    }
    // The second series is about 3.4 times shorter.
    let first = arctan(5, digits, bits, cancel, |done| done * 0.77)?;
    let second = arctan(239, digits, bits, cancel, |done| 0.77 + done * 0.23)?;
    Ok(first * 16 - second * 4)
}

fn agm(digits: usize, bits: u32, cancel: &Cancellation) -> Result<Float, Problem> {
    let mut a = Float::with_val(bits, 1);
    let mut b = Float::with_val(bits, 2).sqrt().recip();
    let mut t = Float::with_val(bits, 0.25);
    let mut p = Float::with_val(bits, 1);
    let steps = (digits as f64).log2().ceil();
    for step in 0..(steps as usize + 5) {
        cancel.check()?;
        cancel.advance(step as f64 / steps.max(1.0) * DIVISION_SHARE);
        let next_a = Float::with_val(bits, &a + &b) / 2;
        let next_b = Float::with_val(bits, &a * &b).sqrt();
        let difference = Float::with_val(bits, &a - &next_a);
        t -= Float::with_val(bits, &p) * difference.pow(2);
        a = next_a;
        b = next_b;
        p *= 2;
        if a == b {
            break;
        }
    }
    Ok(Float::with_val(bits, &a + &b).pow(2) / (Float::with_val(bits, 4) * t))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn algorithms_agree_with_independent_mpfr_pi() {
        for digits in [1, 5, 10, 50, 100, 1000] {
            let precision = Precision::from_digits(Digits::new(digits).expect("valid precision"));
            let expected = Float::with_val(precision.bits() + 128, rug::float::Constant::Pi)
                .to_string_radix(10, Some(digits + 1));
            for algorithm in [
                Algorithm::ChudnovskyNaive,
                Algorithm::ChudnovskyBinarySplitting,
                Algorithm::MachinFormula,
                Algorithm::BorweinQuadratic,
            ] {
                assert_eq!(
                    compute(algorithm, digits, precision, &Cancellation::default())
                        .expect("calculation"),
                    expected,
                    "{algorithm:?}: {digits} digits"
                );
                let progress = Cancellation::default();
                let number = compute_number(algorithm, digits, &progress).expect("calculation");
                assert_eq!(number.rounded, expected, "{algorithm:?}: {digits} digits");
                assert_eq!(number.decimals.len(), digits);
                assert_eq!(progress.progress(), 1.0);
            }
        }
    }
    #[test]
    fn cancelled_calculation_returns_an_error() {
        let cancel = Cancellation::default();
        cancel.cancel();
        assert_eq!(
            compute_number(Algorithm::ChudnovskyBinarySplitting, 1000, &cancel)
                .expect_err("cancelled"),
            Problem::Stopped
        );
    }
    #[test]
    fn desktop_precision_is_validated_before_work_starts() {
        for invalid in ["", "0", "-5", "1.5", "1000001", "abc"] {
            assert!(parse_digits(invalid, 1_000_000).is_err());
        }
        assert_eq!(parse_digits("1 000", 1000), Ok(1000));
        assert_eq!(parse_digits("1_000_000", 1_000_000), Ok(1_000_000));
    }
    #[test]
    fn several_cores_give_the_same_digits() {
        // Large enough for the parallel part of the tree.
        let digits = 60_000;
        let number = |algorithm| {
            compute_number(algorithm, digits, &Cancellation::default()).expect("calculation")
        };
        let tree = number(Algorithm::ChudnovskyBinarySplitting);
        let agm = number(Algorithm::BorweinQuadratic);
        assert_eq!(tree.decimals, agm.decimals);
        assert!(tree.rounded.starts_with("3.14159265358979"));
    }
    #[test]
    fn rounding_carries_through_nines() {
        assert_eq!(round("3.14", "15"), "3.14");
        assert_eq!(round("3.1415", "92"), "3.1416");
        assert_eq!(round("3.1499", "50"), "3.1500");
        assert_eq!(round("3.99", "9"), "4.00");
    }
}
