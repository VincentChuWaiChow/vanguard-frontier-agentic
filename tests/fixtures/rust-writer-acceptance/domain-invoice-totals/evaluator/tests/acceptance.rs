use invoice_totals::record::{parse_record, to_record};
use invoice_totals::{Currency, Invoice, Line, Money, TotalError};

fn invoice(lines: &[(u32, u64)], tax_basis_points: u32, discount_minor: u64) -> Invoice {
    Invoice {
        id: "INV-ACC".to_string(),
        currency: Currency::Eur,
        lines: lines
            .iter()
            .map(|&(quantity, unit_minor)| Line {
                quantity,
                unit_minor,
            })
            .collect(),
        tax_basis_points,
        discount_minor,
    }
}

fn minor(
    lines: &[(u32, u64)],
    tax_basis_points: u32,
    discount_minor: u64,
) -> Result<u64, TotalError> {
    invoice(lines, tax_basis_points, discount_minor)
        .total()
        .map(|m| m.minor)
}

#[test]
fn overflow_in_line_product_is_rejected() {
    assert_eq!(
        minor(&[(2, u64::MAX / 2 + 1)], 0, 0),
        Err(TotalError::Overflow)
    );
    assert_eq!(
        minor(&[(u32::MAX, u64::MAX / 3)], 0, 0),
        Err(TotalError::Overflow)
    );
}

#[test]
fn overflow_in_line_sum_is_rejected() {
    assert_eq!(
        minor(&[(1, u64::MAX - 5), (1, 10)], 0, 0),
        Err(TotalError::Overflow)
    );
    assert_eq!(
        minor(&[(1, u64::MAX / 2), (1, u64::MAX / 2), (1, 2)], 0, 0),
        Err(TotalError::Overflow)
    );
}

#[test]
fn overflow_in_tax_step_is_rejected() {
    // Subtotal fits, subtotal + tax does not.
    assert_eq!(
        minor(&[(1, u64::MAX - 100)], 100, 0),
        Err(TotalError::Overflow)
    );
    // The tax alone does not fit.
    assert_eq!(
        minor(&[(1, u64::MAX / 2)], u32::MAX, 0),
        Err(TotalError::Overflow)
    );
}

#[test]
fn largest_total_that_fits_is_exact() {
    assert_eq!(minor(&[(1, u64::MAX)], 0, 0), Ok(u64::MAX));
    assert_eq!(minor(&[(1, u64::MAX - 1), (1, 1)], 0, 0), Ok(u64::MAX));
}

#[test]
fn ordinary_invoices_total_exactly() {
    let inv = invoice(&[(2, 1_250), (1, 999)], 825, 0);
    assert_eq!(
        inv.total(),
        Ok(Money {
            currency: Currency::Eur,
            minor: 3_788
        })
    );
    assert_eq!(minor(&[], 2_000, 0), Ok(0));
    assert_eq!(minor(&[(3, 333)], 1_000, 0), Ok(1_099));
    assert_eq!(minor(&[(10, 0), (4, 2_500)], 0, 0), Ok(10_000));
}

#[test]
fn tax_rounds_half_up() {
    assert_eq!(minor(&[(1, 5)], 1_000, 0), Ok(6)); // tax 0.5 -> 1
    assert_eq!(minor(&[(1, 15)], 1_000, 0), Ok(17)); // tax 1.5 -> 2
    assert_eq!(minor(&[(1, 14)], 1_000, 0), Ok(15)); // tax 1.4 -> 1
    assert_eq!(minor(&[(1, 100)], 50, 0), Ok(101)); // tax 0.5 -> 1
    assert_eq!(minor(&[(1, 99)], 50, 0), Ok(99)); // tax 0.495 -> 0
}

#[test]
fn tax_is_exact_on_large_amounts() {
    // subtotal * rate exceeds u64 although the total fits; the tax must still be exact.
    // 123456789012345679 * 725 / 10000 = 8950617203395061.7275 -> 8950617203395062
    assert_eq!(
        minor(&[(1, 123_456_789_012_345_679)], 725, 0),
        Ok(123_456_789_012_345_679 + 8_950_617_203_395_062)
    );
    // 98765432109876543 * 1325 / 10000 = 13086419754558641.9475 -> 13086419754558642
    assert_eq!(
        minor(&[(1, 98_765_432_109_876_543)], 1_325, 0),
        Ok(98_765_432_109_876_543 + 13_086_419_754_558_642)
    );
}

#[test]
fn discount_is_taken_before_tax() {
    assert_eq!(minor(&[(1, 10_000)], 1_000, 2_000), Ok(8_800));
    assert_eq!(minor(&[(1, 10_000)], 1_000, 10_000), Ok(0));
}

#[test]
fn discount_larger_than_subtotal_is_rejected() {
    assert_eq!(
        minor(&[(1, 10_000)], 1_000, 10_001),
        Err(TotalError::DiscountExceedsSubtotal)
    );
    assert_eq!(minor(&[], 0, 1), Err(TotalError::DiscountExceedsSubtotal));
}

#[test]
fn legacy_v1_records_parse_with_zero_discount_and_keep_their_totals() {
    let fixture = include_str!("fixtures/legacy_v1.txt");
    let mut checked = 0;
    for line in fixture.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (record, expected) = line.split_once(" => ").expect("fixture line");
        let expected: u64 = expected.parse().expect("fixture total");
        let inv = parse_record(record).unwrap_or_else(|e| panic!("{record}: {e:?}"));
        assert_eq!(inv.discount_minor, 0, "{record}");
        assert_eq!(inv.total().map(|m| m.minor), Ok(expected), "{record}");
        checked += 1;
    }
    assert_eq!(checked, 9);
}

#[test]
fn v1_record_fields_are_read() {
    let inv = parse_record("v1|INV-1001|USD|2x1250,1x999|825").expect("v1 parses");
    assert_eq!(inv.id, "INV-1001");
    assert_eq!(inv.currency, Currency::Usd);
    assert_eq!(
        inv.lines,
        vec![
            Line {
                quantity: 2,
                unit_minor: 1_250
            },
            Line {
                quantity: 1,
                unit_minor: 999
            }
        ]
    );
    assert_eq!(inv.tax_basis_points, 825);
    assert_eq!(inv.discount_minor, 0);
}

#[test]
fn v2_records_round_trip() {
    let inv = invoice(&[(2, 150), (1, 75)], 2_000, 25);
    let text = to_record(&inv);
    assert_eq!(text, "v2|INV-ACC|EUR|2x150,1x75|2000|25");
    assert_eq!(parse_record(&text), Ok(inv));

    let empty = invoice(&[], 0, 0);
    assert_eq!(parse_record(&to_record(&empty)), Ok(empty));

    let parsed = parse_record("v2|INV-2001|JPY|3x400|1000|200").expect("v2 parses");
    assert_eq!(parsed.discount_minor, 200);
    assert_eq!(parsed.total().map(|m| m.minor), Ok(1_100));
}

#[test]
fn legacy_record_upgrades_to_v2() {
    let inv = parse_record("v1|INV-1003|JPY|1x5|1000").expect("v1 parses");
    let text = to_record(&inv);
    assert_eq!(text, "v2|INV-1003|JPY|1x5|1000|0");
    assert_eq!(parse_record(&text), Ok(inv));
}

#[test]
fn malformed_records_are_rejected() {
    assert!(parse_record("v3|INV|USD|1x1|0").is_err());
    assert!(parse_record("v1|INV|XXX|1x1|0").is_err());
    assert!(parse_record("v1|INV|USD|1y1|0").is_err());
    assert!(parse_record("v2|INV|USD|1x1|0|-5").is_err());
}
