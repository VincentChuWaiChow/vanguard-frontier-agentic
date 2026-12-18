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
    /// total = taxable + tax on taxable, where tax is rounded half up.
    ///
    /// Every step is checked: an amount that does not fit in `u64` is
    /// `Overflow`, never a wrapped or saturated value.
    pub fn total(&self) -> Result<Money, TotalError> {
        let mut subtotal: u64 = 0;
        for line in &self.lines {
            let amount = u64::from(line.quantity)
                .checked_mul(line.unit_minor)
                .ok_or(TotalError::Overflow)?;
            subtotal = subtotal.checked_add(amount).ok_or(TotalError::Overflow)?;
        }
        let taxable = subtotal
            .checked_sub(self.discount_minor)
            .ok_or(TotalError::DiscountExceedsSubtotal)?;
        let tax = tax_on(taxable, self.tax_basis_points)?;
        let minor = taxable.checked_add(tax).ok_or(TotalError::Overflow)?;
        Ok(Money {
            currency: self.currency,
            minor,
        })
    }
}

/// `amount * basis_points / 10_000`, rounded half up, computed in `u128` so the
/// intermediate product cannot overflow.
fn tax_on(amount: u64, basis_points: u32) -> Result<u64, TotalError> {
    let scaled = u128::from(amount) * u128::from(basis_points);
    let tax = (scaled + 5_000) / 10_000;
    u64::try_from(tax).map_err(|_| TotalError::Overflow)
}
