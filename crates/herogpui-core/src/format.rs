//! Number formatting for the components that take v3's `formatOptions`.
//!
//! v3 hands `Intl.NumberFormatOptions` to `Meter`, `NumberField`, `ProgressBar`,
//! `ProgressCircle` and `Slider`, which is how a slider reads out `$1,200.00`
//! rather than `1200`. There is no `Intl` here, so this implements the subset
//! those components actually use, with the `en-US` conventions the default theme
//! already assumes: `,` between groups and `.` before the fraction.
//!
//! What is deliberately absent is `locale`. Choosing separators, digit systems
//! and currency placement per locale needs CLDR *number* data, which this crate
//! carries no ICU dependency for -- the date components do, which is why a
//! calendar heads itself in the reader's locale and a number does not follow
//! one. Inventing a partial table would be worse than not offering the prop.

/// `Intl.NumberFormatOptions["style"]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberStyle {
    #[default]
    /// Plain decimal number.
    Decimal,
    /// Multiplies by 100 and appends `%`.
    Percent,
    /// Currency amount; uses `NumberFormat::currency`.
    Currency,
    /// Number with a unit; uses `NumberFormat::unit`.
    Unit,
}

/// `Intl.NumberFormatOptions["currencySign"]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurrencySign {
    #[default]
    /// Negative amounts are prefixed with a minus.
    Standard,
    /// Wraps a negative amount in parentheses instead of prefixing a minus.
    Accounting,
}

/// `Intl.NumberFormatOptions["unitDisplay"]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnitDisplay {
    /// Narrow unit form.
    Narrow,
    #[default]
    /// Short unit form.
    Short,
    /// Long unit form.
    Long,
}

/// The `formatOptions` subset these components use.
#[must_use = "builder methods return a new value; the original is unchanged"]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberFormat {
    /// How the number is styled.
    pub style: NumberStyle,
    /// ISO 4217 code, e.g. `"USD"`. Rendered as a symbol when one is known.
    pub currency: Option<&'static str>,
    /// How negative currency amounts are written.
    pub currency_sign: CurrencySign,
    /// A CLDR unit identifier, e.g. `"kilogram"`.
    pub unit: Option<&'static str>,
    /// How a unit is written.
    pub unit_display: UnitDisplay,
    /// Minimum number of fraction digits, if set.
    pub minimum_fraction_digits: Option<u8>,
    /// Maximum number of fraction digits, if set.
    pub maximum_fraction_digits: Option<u8>,
    /// Whether digit groups are separated.
    pub use_grouping: bool,
}

impl Default for NumberFormat {
    fn default() -> Self {
        Self {
            style: NumberStyle::Decimal,
            currency: None,
            currency_sign: CurrencySign::Standard,
            unit: None,
            unit_display: UnitDisplay::Short,
            minimum_fraction_digits: None,
            maximum_fraction_digits: None,
            use_grouping: true,
        }
    }
}

impl NumberFormat {
    /// `{style: "decimal"}`, the default format.
    pub fn decimal() -> Self {
        Self::default()
    }

    /// `{style: "percent"}` — v3's default for `ProgressBar` and `Meter`.
    pub fn percent() -> Self {
        Self {
            style: NumberStyle::Percent,
            ..Default::default()
        }
    }

    /// `{style: "currency", currency: code}`.
    pub fn currency(code: &'static str) -> Self {
        Self {
            style: NumberStyle::Currency,
            currency: Some(code),
            ..Default::default()
        }
    }

    /// `{style: "unit", unit: name}`.
    pub fn unit(name: &'static str) -> Self {
        Self {
            style: NumberStyle::Unit,
            unit: Some(name),
            ..Default::default()
        }
    }

    /// Sets how negative currency amounts are written.
    pub fn currency_sign(mut self, sign: CurrencySign) -> Self {
        self.currency_sign = sign;
        self
    }

    /// Sets how a unit is written.
    pub fn unit_display(mut self, display: UnitDisplay) -> Self {
        self.unit_display = display;
        self
    }

    /// Sets the minimum number of fraction digits.
    pub fn minimum_fraction_digits(mut self, n: u8) -> Self {
        self.minimum_fraction_digits = Some(n);
        self
    }

    /// Sets the maximum number of fraction digits.
    pub fn maximum_fraction_digits(mut self, n: u8) -> Self {
        self.maximum_fraction_digits = Some(n);
        self
    }

    /// Sets whether digit groups are separated.
    pub fn use_grouping(mut self, v: bool) -> Self {
        self.use_grouping = v;
        self
    }

    /// Intl lowers the implicit minimum if an explicit maximum requires it.
    fn fraction_range(&self) -> (u8, u8) {
        let (default_min, default_max) = match self.style {
            NumberStyle::Percent => (0, 0),
            NumberStyle::Currency if self.currency == Some("JPY") => (0, 0),
            NumberStyle::Currency => (2, 2),
            _ => (0, 3),
        };
        let min = self.minimum_fraction_digits.unwrap_or_else(|| {
            default_min.min(self.maximum_fraction_digits.unwrap_or(default_min))
        });
        // An explicit minimum raises the maximum with it, as `Intl` does.
        let max = self.maximum_fraction_digits.unwrap_or(default_max.max(min));
        (min, max.max(min))
    }

    /// Formats `value`, applying the style's own scaling (`percent` × 100).
    // `value.abs() == 1.0` picks the singular unit name. Intl's plural rules
    // are exact too — 0.999 is "inches", not "inch" — so a tolerance here would
    // be a behaviour change, not a fix.
    pub fn format(&self, value: f64) -> String {
        let negative = value.is_sign_negative() && !value.is_nan();
        let digits = self.digits(value.abs());

        let body = match self.style {
            NumberStyle::Percent => format!("{digits}%"),
            NumberStyle::Currency => format!("{}{digits}", currency_symbol(self.currency)),
            NumberStyle::Unit => match (self.unit, self.unit_display) {
                (Some(u), UnitDisplay::Long) => {
                    // English pluralises on *exactly* one: 1.5 kilograms is
                    // plural, so a tolerance would read the grammar wrong.
                    #[expect(
                        clippy::float_cmp,
                        reason = "English pluralises on exactly one: 1.5 kilograms is plural, so a tolerance would read the grammar wrong"
                    )]
                    let singular = value.abs() == 1.0;
                    format!("{digits} {}", long_unit(u, singular))
                }
                (Some(u), UnitDisplay::Narrow) => format!("{digits}{}", short_unit(u)),
                (Some(u), UnitDisplay::Short) => format!("{digits} {}", short_unit(u)),
                (None, _) => digits,
            },
            NumberStyle::Decimal => digits,
        };

        match (negative, self.style, self.currency_sign) {
            (true, NumberStyle::Currency, CurrencySign::Accounting) => format!("({body})"),
            (true, _, _) => format!("-{body}"),
            (false, _, _) => body,
        }
    }

    /// The digit run: rounded to the fraction range, then grouped.
    fn digits(&self, magnitude: f64) -> String {
        let (min, max) = self.fraction_range();
        if !magnitude.is_finite() {
            return magnitude.to_string();
        }
        // Shift and round the shortest decimal representation. Multiplying
        // in binary first can put 0.145 just below the 14.5% tie.
        let raw = magnitude.to_string();
        let mut point = raw.find('.').unwrap_or(raw.len());
        let mut digits = raw.into_bytes();
        if point < digits.len() {
            digits.remove(point);
        }
        if self.style == NumberStyle::Percent {
            point += 2;
        }
        let end = point + usize::from(max);
        let round_up = digits.get(end).is_some_and(|&d| d >= b'5');
        digits.resize(end, b'0');
        if round_up {
            if let Some(i) = digits.iter().rposition(|&d| d != b'9') {
                digits[i] += 1;
                digits[i + 1..].fill(b'0');
            } else {
                digits.fill(b'0');
                digits.insert(0, b'1');
                point += 1;
            }
        }
        while digits.len() > point + usize::from(min) && digits.last() == Some(&b'0') {
            digits.pop();
        }
        if digits.len() > point {
            digits.insert(point, b'.');
        }
        let start = digits[..point]
            .iter()
            .position(|&d| d != b'0')
            .unwrap_or(point - 1);
        let text = String::from_utf8(digits[start..].to_vec()).expect("decimal digits are ASCII");
        let (int, frac) = match text.split_once('.') {
            Some((i, f)) => (i.to_owned(), Some(f.to_owned())),
            None => (text, None),
        };
        let int = if self.use_grouping { group(&int) } else { int };
        match frac {
            Some(f) => format!("{int}.{f}"),
            None => int,
        }
    }
}

/// Inserts `,` every three digits from the right.
fn group(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The symbol for the currencies v3's examples use; anything else keeps its
/// code, which is what `Intl` falls back to for an unknown one.
fn currency_symbol(code: Option<&str>) -> String {
    match code {
        Some("USD") => "$".into(),
        Some("EUR") => "€".into(),
        Some("GBP") => "£".into(),
        Some("JPY") => "¥".into(),
        Some(other) => format!("{other} "),
        None => String::new(),
    }
}

fn short_unit(unit: &str) -> &str {
    match unit {
        "kilogram" => "kg",
        "gram" => "g",
        "pound" => "lb",
        "meter" => "m",
        "centimeter" => "cm",
        "kilometer" => "km",
        "mile" => "mi",
        "liter" => "L",
        "byte" => "byte",
        "kilobyte" => "kB",
        "megabyte" => "MB",
        "gigabyte" => "GB",
        "second" => "sec",
        "minute" => "min",
        "hour" => "hr",
        "day" => "day",
        "percent" => "%",
        "celsius" => "°C",
        "fahrenheit" => "°F",
        other => other,
    }
}

fn long_unit(unit: &str, singular: bool) -> String {
    if singular {
        unit.to_owned()
    } else {
        // English plurals for the unit names above; none of them is irregular.
        match unit {
            "inch" => "inches".to_owned(),
            other => format!("{other}s"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_groups_thousands() {
        assert_eq!(NumberFormat::decimal().format(1234567.0), "1,234,567");
        assert_eq!(NumberFormat::decimal().format(999.0), "999");
        assert_eq!(
            NumberFormat::decimal()
                .use_grouping(false)
                .format(1234567.0),
            "1234567"
        );
    }

    #[test]
    fn percent_scales_by_a_hundred() {
        assert_eq!(NumberFormat::percent().format(0.42), "42%");
        // v3's ProgressBar hands a 0..1 fraction, so 1.0 must read as 100%.
        assert_eq!(NumberFormat::percent().format(1.0), "100%");
    }

    #[test]
    fn intl_fraction_defaults_and_half_expand() {
        let percent = NumberFormat::percent();
        for (n, label) in [
            (0.751, "75%"),
            (0.125, "13%"),
            (0.145, "15%"),
            (-0.005, "-1%"),
            (0.995, "100%"),
            (0.004, "0%"),
        ] {
            assert_eq!(percent.format(n), label);
        }
        assert_eq!(percent.maximum_fraction_digits(1).format(0.7515), "75.2%");
        assert_eq!(NumberFormat::currency("USD").format(1.005), "$1.01");
        assert_eq!(
            NumberFormat::currency("USD")
                .maximum_fraction_digits(0)
                .format(9.5),
            "$10"
        );
        assert_eq!(NumberFormat::currency("JPY").format(1.5), "¥2");
    }

    #[test]
    fn currency_defaults_to_two_fraction_digits() {
        assert_eq!(NumberFormat::currency("USD").format(1200.0), "$1,200.00");
        assert_eq!(NumberFormat::currency("EUR").format(0.5), "€0.50");
        // An unknown code keeps its code, as Intl does.
        assert_eq!(NumberFormat::currency("XYZ").format(3.0), "XYZ 3.00");
    }

    #[test]
    fn accounting_parenthesises_a_negative() {
        let f = NumberFormat::currency("EUR").currency_sign(CurrencySign::Accounting);
        assert_eq!(f.format(-12.0), "(€12.00)");
        assert_eq!(f.format(12.0), "€12.00");
        // `standard` keeps the minus sign in front of the symbol.
        assert_eq!(NumberFormat::currency("EUR").format(-12.0), "-€12.00");
    }

    #[test]
    fn fraction_digits_pad_and_trim() {
        let f = NumberFormat::decimal()
            .minimum_fraction_digits(2)
            .maximum_fraction_digits(2);
        assert_eq!(f.format(3.0), "3.00");
        assert_eq!(f.format(3.456), "3.46");
        // Trailing zeros above the minimum are dropped, as Intl drops them.
        assert_eq!(NumberFormat::decimal().format(2.50), "2.5");
        assert_eq!(NumberFormat::decimal().format(2.0), "2");
    }

    #[test]
    fn units_render_short_narrow_and_long() {
        let kg = NumberFormat::unit("kilogram");
        assert_eq!(kg.format(5.0), "5 kg");
        assert_eq!(
            kg.clone().unit_display(UnitDisplay::Narrow).format(5.0),
            "5kg"
        );
        assert_eq!(
            kg.clone().unit_display(UnitDisplay::Long).format(5.0),
            "5 kilograms"
        );
        assert_eq!(kg.unit_display(UnitDisplay::Long).format(1.0), "1 kilogram");
    }

    #[test]
    fn an_explicit_minimum_raises_the_maximum() {
        // Intl throws when max < min; raising max is the sane resolution.
        let f = NumberFormat::decimal().minimum_fraction_digits(4);
        assert_eq!(f.format(1.5), "1.5000");
    }
}

/// `Intl.DateTimeFormatOptions["month"]` subset used by [`DateFormatOptions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DateMonthStyle {
    /// Full month name (`"January"`).
    #[default]
    Long,
    /// Abbreviated month name (`"Jan"`).
    Short,
    /// Narrow month symbol (`"J"`).
    Narrow,
    /// Numeric month without zero padding (`"1"`).
    Numeric,
    /// Two-digit zero-padded month (`"01"`).
    TwoDigit,
}

/// `Intl.DateTimeFormatOptions["year"]` subset used by [`DateFormatOptions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DateYearStyle {
    /// Full numeric year (`"2026"`).
    #[default]
    Numeric,
    /// Two-digit year (`"26"`).
    TwoDigit,
}

/// `Intl.DateTimeFormatOptions["era"]` subset used by [`DateFormatOptions`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DateEraStyle {
    /// Full era name (`"Anno Domini"`, `"Buddhist Era"`).
    Long,
    /// Abbreviated era (`"AD"`, `"BE"`).
    Short,
    /// Narrow era designator (`"A"`).
    Narrow,
}

/// Heading and year-cell formatting options (`DateFormatterOptions` / `Intl.DateTimeFormatOptions`).
#[must_use = "builder methods return a new value; the original is unchanged"]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DateFormatOptions {
    /// Month formatting style (`month`).
    pub month: Option<DateMonthStyle>,
    /// Year formatting style (`year`).
    pub year: Option<DateYearStyle>,
    /// Era formatting style (`era`).
    pub era: Option<DateEraStyle>,
    /// Calendar identifier override (`calendar`, e.g. `"gregory"`, `"buddhist"`, `"japanese"`).
    pub calendar: Option<crate::SharedString>,
}

impl DateFormatOptions {
    /// Creates empty formatting options that preserve component defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `month`.
    pub fn month(mut self, month: DateMonthStyle) -> Self {
        self.month = Some(month);
        self
    }

    /// Sets `year`.
    pub fn year(mut self, year: DateYearStyle) -> Self {
        self.year = Some(year);
        self
    }

    /// Sets `era`.
    pub fn era(mut self, era: DateEraStyle) -> Self {
        self.era = Some(era);
        self
    }

    /// Sets `calendar` (`Intl.DateTimeFormatOptions.calendar` identifier).
    pub fn calendar(mut self, calendar: impl Into<crate::SharedString>) -> Self {
        self.calendar = Some(calendar.into());
        self
    }

    /// Returns `true` when no formatting fields are set.
    pub fn is_empty(&self) -> bool {
        self.month.is_none()
            && self.year.is_none()
            && self.era.is_none()
            && self.calendar.as_ref().is_none_or(|c| c.is_empty())
    }
}
