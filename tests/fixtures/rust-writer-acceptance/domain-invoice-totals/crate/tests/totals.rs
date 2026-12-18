use invoice_totals::{Currency, Invoice, Line, TotalError};

fn invoice(lines: Vec<Line>, tax_basis_points: u32) -> Invoice {
    Invoice {
        id: "INV-T".to_string(),
        currency: Currency::Usd,
        lines,
        tax_basis_points,
        discount_minor: 0,
    }
}

#[test]
fn simple_invoice_totals() {
    let inv = invoice(
        vec![
            Line {
                quantity: 2,
                unit_minor: 1_000,
            },
            Line {
                quantity: 1,
                unit_minor: 500,
            },
        ],
        1_000,
    );
    assert_eq!(inv.total().map(|m| m.minor), Ok(2_750));
}

#[test]
fn overflowing_invoice_is_rejected() {
    let inv = invoice(
        vec![Line {
            quantity: 3,
            unit_minor: u64::MAX / 2,
        }],
        0,
    );
    assert_eq!(inv.total(), Err(TotalError::Overflow));
}
