//! Pipe-delimited invoice records.
//!
//! v1: `v1|<id>|<currency>|<qty>x<unit>,<qty>x<unit>|<tax_bp>`
//! v2: `v2|<id>|<currency>|<qty>x<unit>,<qty>x<unit>|<tax_bp>|<discount>`
//!
//! The lines field may be empty (an invoice with no lines).

use std::fmt;
use std::str::FromStr;

use crate::{Currency, Invoice, Line};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    UnknownVersion(String),
    FieldCount { expected: usize, found: usize },
    UnknownCurrency(String),
    BadNumber(String),
    BadLine(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnknownVersion(v) => write!(f, "unknown record version {v:?}"),
            ParseError::FieldCount { expected, found } => {
                write!(f, "expected {expected} fields, found {found}")
            }
            ParseError::UnknownCurrency(c) => write!(f, "unknown currency {c:?}"),
            ParseError::BadNumber(n) => write!(f, "invalid number {n:?}"),
            ParseError::BadLine(l) => write!(f, "invalid line {l:?}"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_record(input: &str) -> Result<Invoice, ParseError> {
    let fields: Vec<&str> = input.trim().split('|').collect();
    // v1 predates the discount field; v2 carries it as the sixth field.
    let expected = match fields[0] {
        "v1" => 5,
        "v2" => 6,
        other => return Err(ParseError::UnknownVersion(other.to_string())),
    };
    if fields.len() != expected {
        return Err(ParseError::FieldCount {
            expected,
            found: fields.len(),
        });
    }
    let currency = Currency::from_code(fields[2])
        .ok_or_else(|| ParseError::UnknownCurrency(fields[2].to_string()))?;
    let discount_minor = match fields.get(5) {
        Some(field) => number(field)?,
        None => 0,
    };
    Ok(Invoice {
        id: fields[1].to_string(),
        currency,
        lines: parse_lines(fields[3])?,
        tax_basis_points: number(fields[4])?,
        discount_minor,
    })
}

/// Writes the current (v2) format.
pub fn to_record(invoice: &Invoice) -> String {
    let lines: Vec<String> = invoice
        .lines
        .iter()
        .map(|l| format!("{}x{}", l.quantity, l.unit_minor))
        .collect();
    format!(
        "v2|{}|{}|{}|{}|{}",
        invoice.id,
        invoice.currency.code(),
        lines.join(","),
        invoice.tax_basis_points,
        invoice.discount_minor
    )
}

fn parse_lines(field: &str) -> Result<Vec<Line>, ParseError> {
    if field.is_empty() {
        return Ok(Vec::new());
    }
    field
        .split(',')
        .map(|item| {
            let (qty, unit) = item
                .split_once('x')
                .ok_or_else(|| ParseError::BadLine(item.to_string()))?;
            Ok(Line {
                quantity: number(qty)?,
                unit_minor: number(unit)?,
            })
        })
        .collect()
}

fn number<T: FromStr>(text: &str) -> Result<T, ParseError> {
    text.parse()
        .map_err(|_| ParseError::BadNumber(text.to_string()))
}
