//! Invoice totals in integer minor units (cents, yen, ...).

pub mod record;

/// Currencies the billing system issues invoices in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Usd,
    Eur,
    Jpy,
}

impl Currency {
    /// Parses an ISO 4217 code as written in records.
    pub fn from_code(code: &str) -> Option<Currency> {
        match code {
            "USD" => Some(Currency::Usd),
            "EUR" => Some(Currency::Eur),
            "JPY" => Some(Currency::Jpy),
            _ => None,
        }
    }

    /// The ISO 4217 code written in records.
    pub fn code(self) -> &'static str {
        match self {
            Currency::Usd => "USD",
            Currency::Eur => "EUR",
            Currency::Jpy => "JPY",
        }
    }
}

/// An amount in minor units of one currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    pub currency: Currency,
    pub minor: u64,
}

/// One invoice line: `quantity` units at `unit_minor` each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub quantity: u32,
    pub unit_minor: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoice {
    pub id: String,
    pub currency: Currency,
    pub lines: Vec<Line>,
    /// Tax rate in basis points: 825 means 8.25 %.
    pub tax_basis_points: u32,
    /// Flat discount in minor units, taken off the subtotal before tax.
    /// Added in record format v2; v1 records carry no discount.
    pub discount_minor: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TotalError {
    /// The amount does not fit in `u64` minor units.
    Overflow,
    /// The discount is larger than the subtotal it applies to.
    DiscountExceedsSubtotal,
}

impl std::fmt::Display for TotalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TotalError::Overflow => f.write_str("invoice total overflows u64 minor units"),
            TotalError::DiscountExceedsSubtotal => f.write_str("discount exceeds subtotal"),
        }
    }
}

impl std::error::Error for TotalError {}

impl Invoice {
    /// subtotal = sum of quantity * unit; taxable = subtotal - discount;
    /// total = taxable + tax on taxable, where tax is rounded half up to the
    /// nearest minor unit.
    pub fn total(&self) -> Result<Money, TotalError> {
        let mut subtotal: u64 = 0;
        for line in &self.lines {
            subtotal =
                subtotal.wrapping_add(u64::from(line.quantity).wrapping_mul(line.unit_minor));
        }
        let taxable = subtotal.wrapping_sub(self.discount_minor);
        let tax = taxable
            .wrapping_mul(u64::from(self.tax_basis_points))
            .wrapping_add(5_000)
            / 10_000;
        Ok(Money {
            currency: self.currency,
            minor: taxable.wrapping_add(tax),
        })
    }
}
