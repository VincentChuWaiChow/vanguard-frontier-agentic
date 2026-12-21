//! A small payment state machine.
//!
//! `Draft -> Authorized -> Captured -> Refunded`, with `Voided` reachable from
//! `Draft` or `Authorized`. Refunds may be partial; their running total never
//! exceeds the captured amount.

use std::fmt;

/// Lifecycle state of a [`Payment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Draft,
    Authorized,
    Captured,
    Refunded,
    Voided,
}

/// An input to [`Payment::apply`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Authorize `amount` minor units. Only valid in `Draft`.
    Authorize { amount: u64 },
    /// Capture the full authorized amount. Only valid in `Authorized`.
    Capture,
    /// Refund `amount` minor units of the captured amount.
    Refund { amount: u64 },
    /// Cancel before capture.
    Void,
}

/// Why an event was rejected. A rejected event leaves the payment unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    /// The event is not allowed in the current state.
    Illegal { from: State, event: Event },
    /// Authorize or Refund with an amount of zero.
    ZeroAmount,
    /// The refund would take the refunded total above the captured amount.
    RefundExceedsCaptured { requested: u64, remaining: u64 },
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Illegal { from, event } => write!(f, "{event:?} is not allowed in {from:?}"),
            Self::ZeroAmount => f.write_str("amount must be greater than zero"),
            Self::RefundExceedsCaptured {
                requested,
                remaining,
            } => write!(f, "refund of {requested} exceeds remaining {remaining}"),
        }
    }
}

impl std::error::Error for TransitionError {}

/// A payment and its refund ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    state: State,
    amount: u64,
    refunded: u64,
}

impl Default for Payment {
    fn default() -> Self {
        Self::new()
    }
}

impl Payment {
    /// A new payment in `Draft`.
    pub fn new() -> Self {
        Self {
            state: State::Draft,
            amount: 0,
            refunded: 0,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// The authorized amount (zero while in `Draft`).
    pub fn authorized(&self) -> u64 {
        self.amount
    }

    /// The captured amount (zero unless the payment was captured).
    pub fn captured(&self) -> u64 {
        match self.state {
            State::Captured | State::Refunded => self.amount,
            _ => 0,
        }
    }

    /// The running total of accepted refunds.
    pub fn refunded(&self) -> u64 {
        self.refunded
    }

    /// How much may still be refunded.
    pub fn refundable(&self) -> u64 {
        self.captured() - self.refunded
    }

    /// Apply one event. On error the payment is left unchanged.
    pub fn apply(&mut self, event: Event) -> Result<(), TransitionError> {
        match (self.state, event) {
            (State::Draft, Event::Authorize { amount }) => {
                if amount == 0 {
                    return Err(TransitionError::ZeroAmount);
                }
                self.amount = amount;
                self.state = State::Authorized;
            }
            (State::Authorized, Event::Capture) => self.state = State::Captured,
            (State::Draft | State::Authorized, Event::Void) => self.state = State::Voided,
            (State::Captured | State::Refunded | State::Voided, Event::Refund { amount }) => {
                if amount == 0 {
                    return Err(TransitionError::ZeroAmount);
                }
                let remaining = self.amount - self.refunded;
                if amount > remaining {
                    return Err(TransitionError::RefundExceedsCaptured {
                        requested: amount,
                        remaining,
                    });
                }
                self.refunded += amount;
                self.state = State::Refunded;
            }
            (from, event) => return Err(TransitionError::Illegal { from, event }),
        }
        Ok(())
    }
}
