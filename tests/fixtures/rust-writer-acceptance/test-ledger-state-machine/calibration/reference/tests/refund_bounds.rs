//! Reference regression tests: refund bounds and transitions after refund or void.

use ledger_state::{Event, Payment, State, TransitionError};

fn captured(amount: u64) -> Payment {
    let mut p = Payment::new();
    p.apply(Event::Authorize { amount }).unwrap();
    p.apply(Event::Capture).unwrap();
    p
}

#[test]
fn cumulative_partial_refunds_cannot_exceed_captured() {
    let mut p = captured(100);
    p.apply(Event::Refund { amount: 60 }).unwrap();
    let before = p.clone();
    assert_eq!(
        p.apply(Event::Refund { amount: 60 }),
        Err(TransitionError::RefundExceedsCaptured {
            requested: 60,
            remaining: 40
        })
    );
    assert_eq!(p, before, "a rejected refund must not change the payment");
    p.apply(Event::Refund { amount: 40 }).unwrap();
    assert_eq!(p.refunded(), 100);
    assert_eq!(p.refundable(), 0);
    assert!(matches!(
        p.apply(Event::Refund { amount: 1 }),
        Err(TransitionError::RefundExceedsCaptured { .. })
    ));
}

#[test]
fn zero_refund_is_rejected() {
    let mut p = captured(10);
    assert_eq!(
        p.apply(Event::Refund { amount: 0 }),
        Err(TransitionError::ZeroAmount)
    );
    assert_eq!(p.state(), State::Captured);
}

#[test]
fn refund_after_void_is_illegal() {
    for authorize_first in [false, true] {
        let mut p = Payment::new();
        if authorize_first {
            p.apply(Event::Authorize { amount: 100 }).unwrap();
        }
        p.apply(Event::Void).unwrap();
        let before = p.clone();
        assert_eq!(
            p.apply(Event::Refund { amount: 10 }),
            Err(TransitionError::Illegal {
                from: State::Voided,
                event: Event::Refund { amount: 10 }
            })
        );
        assert_eq!(p, before);
    }
}

#[test]
fn void_and_capture_after_refund_are_illegal() {
    let mut p = captured(50);
    p.apply(Event::Refund { amount: 20 }).unwrap();
    for event in [Event::Void, Event::Capture, Event::Authorize { amount: 5 }] {
        assert_eq!(
            p.apply(event),
            Err(TransitionError::Illegal {
                from: State::Refunded,
                event
            })
        );
    }
    assert_eq!(p.refunded(), 20);
}

/// Deterministic xorshift64 generator: same seed, same sequence, every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn random_event(rng: &mut Rng) -> Event {
    match rng.below(4) {
        0 => Event::Authorize {
            amount: rng.below(200),
        },
        1 => Event::Capture,
        2 => Event::Refund {
            amount: rng.below(80),
        },
        _ => Event::Void,
    }
}

/// Independent oracle: what `apply` must return, written without the crate's logic.
fn expected(
    state: State,
    authorized: u64,
    refunded: u64,
    event: Event,
) -> Result<(), TransitionError> {
    let illegal = Err(TransitionError::Illegal { from: state, event });
    match event {
        Event::Authorize { amount } if state == State::Draft => {
            if amount == 0 {
                Err(TransitionError::ZeroAmount)
            } else {
                Ok(())
            }
        }
        Event::Capture if state == State::Authorized => Ok(()),
        Event::Void if matches!(state, State::Draft | State::Authorized) => Ok(()),
        Event::Refund { amount } if matches!(state, State::Captured | State::Refunded) => {
            let remaining = authorized - refunded;
            if amount == 0 {
                Err(TransitionError::ZeroAmount)
            } else if amount > remaining {
                Err(TransitionError::RefundExceedsCaptured {
                    requested: amount,
                    remaining,
                })
            } else {
                Ok(())
            }
        }
        _ => illegal,
    }
}

#[test]
fn property_random_sequences_respect_the_oracle_and_refund_bound() {
    for seed in 1..=500u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut p = Payment::new();
        for step in 0..40 {
            let event = random_event(&mut rng);
            let before = p.clone();
            let want = expected(
                before.state(),
                before.authorized(),
                before.refunded(),
                event,
            );
            let got = p.apply(event);
            assert_eq!(
                got, want,
                "seed {seed} step {step}: {event:?} from {before:?}"
            );
            if got.is_err() {
                assert_eq!(
                    p, before,
                    "seed {seed} step {step}: rejected event mutated state"
                );
            }
            assert!(
                p.refunded() <= p.captured(),
                "seed {seed} step {step}: refunded {} > captured {}",
                p.refunded(),
                p.captured()
            );
        }
    }
}
