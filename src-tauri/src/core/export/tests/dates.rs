use crate::core::export::dates::{format_date, format_iso};
use crate::core::export::format_clock;
use crate::core::i18n::Locale;

#[test]
fn clock_switches_to_hours_from_one_hour() {
    assert_eq!(format_clock(0), "00:00");
    assert_eq!(format_clock(999), "00:00");
    assert_eq!(format_clock(59_999), "00:59");
    assert_eq!(format_clock(307_000), "05:07");
    assert_eq!(format_clock(3_599_999), "59:59");
    assert_eq!(format_clock(3_600_000), "1:00:00");
    assert_eq!(format_clock(3_725_000), "1:02:05");
    assert_eq!(format_clock(36_000_000 * 3), "30:00:00");
}

#[test]
fn russian_dates_are_numeric() {
    assert_eq!(format_date(0, Locale::Ru), "01.01.1970");
    assert_eq!(format_date(1_766_311_500, Locale::Ru), "21.12.2025");
    assert_eq!(format_date(951_782_400, Locale::Ru), "29.02.2000");
}

#[test]
fn english_dates_name_the_month() {
    assert_eq!(format_date(0, Locale::En), "1 Jan 1970");
    assert_eq!(format_date(1_766_311_500, Locale::En), "21 Dec 2025");
    assert_eq!(format_date(951_782_400, Locale::En), "29 Feb 2000");
}

#[test]
fn iso_timestamp_is_utc() {
    assert_eq!(format_iso(1_766_311_500), "2025-12-21T10:05:00Z");
}
