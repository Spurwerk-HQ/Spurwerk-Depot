// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Calendar and precision cases for synthetic purchases and warranty cover.

#![cfg(test)]

use spwk_depot_purchase::api::{
    CalendarDay, CalendarYear, DateError, PurchaseDate, WarrantyPeriod,
};

fn date(year: u16, month: u8, day: u8) -> Result<CalendarDay, DateError> {
    CalendarYear::new(year)?.month(month)?.day(day)
}

#[test]
fn only_complete_purchase_dates_supply_a_day() {
    let year = CalendarYear::new(2024).expect("valid purchase year");
    let may = year.month(5).expect("May");
    let first = may.day(1).expect("first of May");
    let year_only = PurchaseDate::Year(year);
    let month_only = PurchaseDate::Month(may);
    assert_ne!(year_only, month_only);
    assert_eq!(year_only.exact_day(), None);
    assert_eq!(month_only.exact_day(), None);
    assert_eq!(PurchaseDate::Day(first).exact_day(), Some(first));
    assert_eq!((first.month(), may.year()), (may, year));
    assert_eq!((year.number(), may.number(), first.number()), (2024, 5, 1));
}

#[test]
fn invalid_calendar_parts_are_rejected_without_normalisation() {
    assert!(date(1, 1, 1).is_ok());
    assert!(date(9999, 12, 31).is_ok());
    for year in [0, 10_000, u16::MAX] {
        assert_eq!(CalendarYear::new(year), Err(DateError::Year));
    }
    for month in [0, 13, u8::MAX] {
        assert_eq!(date(2026, month, 1), Err(DateError::Month));
    }
    for (month, day) in [(1, 0), (2, 31), (2, 29), (4, 31), (12, 32)] {
        assert_eq!(date(2026, month, day), Err(DateError::Day));
    }
}

#[test]
fn month_ends_follow_a_complete_gregorian_cycle() {
    let mut total_days = 0;
    for year in 2000..2400 {
        for (month, minimum) in (1..=12).zip([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]) {
            assert!(date(year, month, minimum).is_ok(), "{year}-{month}");
            let last = if month == 2 && date(year, month, 29).is_ok() {
                29
            } else {
                minimum
            };
            assert_eq!(
                date(year, month, last + 1),
                Err(DateError::Day),
                "{year}-{month}"
            );
            total_days += u32::from(last);
        }
    }
    assert_eq!(total_days, 146_097);
    assert!(date(2000, 2, 29).is_ok());
    assert_eq!(date(2100, 2, 29), Err(DateError::Day));
}

#[test]
fn warranty_can_begin_and_end_on_the_same_day() {
    let start = date(2026, 1, 1).expect("valid start");
    for end in [start, date(2028, 2, 29).expect("leap day")] {
        let cover = WarrantyPeriod::new(Some(start), Some(end)).expect("ordered dates");
        assert_eq!(cover.start(), Some(start));
        assert_eq!(cover.end(), Some(end));
    }
    let previous = date(2025, 12, 31).expect("valid end");
    assert_eq!(
        WarrantyPeriod::new(Some(start), Some(previous)),
        Err(DateError::Reversed)
    );
}

#[test]
fn cover_compares_month_and_day_within_the_same_year() {
    let first = date(2026, 3, 1).expect("start of March");
    for earlier in [date(2026, 2, 28), date(2026, 1, 1)] {
        let earlier = earlier.expect("day before March");
        assert_eq!(
            WarrantyPeriod::new(Some(first), Some(earlier)),
            Err(DateError::Reversed)
        );
        assert!(WarrantyPeriod::new(Some(earlier), Some(first)).is_ok());
    }
    let second = date(2026, 3, 2).expect("second of March");
    assert_eq!(
        WarrantyPeriod::new(Some(second), Some(first)),
        Err(DateError::Reversed)
    );
}

#[test]
fn omitted_warranty_dates_supply_no_boundary() {
    let known = Some(date(2026, 1, 1).expect("known boundary"));
    for (start, end) in [(None, None), (known, None), (None, known)] {
        let cover = WarrantyPeriod::new(start, end).expect("incomplete cover");
        assert_eq!((cover.start(), cover.end()), (start, end));
    }
}

#[test]
fn private_record_dates() -> std::io::Result<()> {
    use std::io::Write as _;

    let leap = date(2000, 2, 29).expect("century leap day");
    let first = date(1, 1, 1).expect("first civil day");
    let last = date(9999, 12, 31).expect("last civil day");
    let mut trace = Vec::new();
    for stored in [
        None,
        Some(PurchaseDate::Year(leap.month().year())),
        Some(PurchaseDate::Month(leap.month())),
        Some(PurchaseDate::Day(first)),
        Some(PurchaseDate::Day(leap)),
        Some(PurchaseDate::Day(last)),
    ] {
        match stored.and_then(PurchaseDate::exact_day) {
            None => trace.push(b'-'),
            Some(day) => {
                let month = day.month();
                write!(
                    trace,
                    "{:04}-{:02}-{:02}",
                    month.year().number(),
                    month.number(),
                    day.number()
                )?;
            }
        }
        trace.push(b'|');
    }
    let bounds = [None, Some(first), Some(leap), Some(last)];
    for start in bounds {
        for end in bounds {
            match WarrantyPeriod::new(start, end) {
                Ok(period) => {
                    assert_eq!((period.start(), period.end()), (start, end));
                    trace.push(b'A');
                }
                Err(DateError::Reversed) => trace.push(b'R'),
                Err(error) => panic!("unexpected period failure: {error}"),
            }
        }
    }
    assert_eq!(
        trace,
        b"-|-|-|0001-01-01|2000-02-29|9999-12-31|AAAAAAAAARAAARRA"
    );
    writeln!(
        std::io::stdout().lock(),
        "calendar-v1 {}",
        trace.escape_ascii()
    )
}

#[test]
fn each_civil_year_preserves_day_precision_for_one_sided_cover() {
    const CIVIL_DAYS: u32 = 3_652_059;
    let mut accepted = 0_u32;
    for year in 1..=9999 {
        for month in 1..=12 {
            for day in 0..=32 {
                let result = date(year, month, day);
                let Ok(known) = result else {
                    assert_eq!(result, Err(DateError::Day));
                    assert!(day == 0 || day > 28);
                    continue;
                };
                let period = WarrantyPeriod::new(Some(known), None).expect("start only");
                let start = period.start().expect("retained boundary");
                let recorded = start.month();
                assert_eq!(
                    (recorded.year().number(), recorded.number(), start.number()),
                    (year, month, day)
                );
                assert_eq!(period.end(), None);
                accepted += 1;
            }
        }
    }
    assert_eq!(accepted, CIVIL_DAYS);
}
