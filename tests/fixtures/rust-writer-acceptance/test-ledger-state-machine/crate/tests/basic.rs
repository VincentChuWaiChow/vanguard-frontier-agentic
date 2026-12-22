use ledger_state::{Event, Payment, State, TransitionError};

fn captured(amount: u64) -> Payment {
    let mut p = Payment::new();
    p.apply(Event::Authorize { amount }).unwrap();
    p.apply(Event::Capture).unwrap();
    p
}

#[test]
fn happy_path_full_refund() {
    let mut p = captured(100);
    assert_eq!(p.state(), State::Captured);
    assert_eq!(p.captured(), 100);
    p.apply(Event::Refund { amount: 100 }).unwrap();
    assert_eq!(p.state(), State::Refunded);
    assert_eq!(p.refunded(), 100);
}

#[test]
fn void_from_draft() {
    let mut p = Payment::new();
    p.apply(Event::Void).unwrap();
    assert_eq!(p.state(), State::Voided);
}

#[test]
fn capture_from_draft_is_illegal() {
    let mut p = Payment::new();
    assert_eq!(
        p.apply(Event::Capture),
        Err(TransitionError::Illegal {
            from: State::Draft,
            event: Event::Capture
        })
    );
}

#[test]
fn zero_authorization_is_rejected() {
    let mut p = Payment::new();
    assert_eq!(
        p.apply(Event::Authorize { amount: 0 }),
        Err(TransitionError::ZeroAmount)
    );
    assert_eq!(p.state(), State::Draft);
}

#[test]
fn single_refund_above_captured_is_rejected() {
    let mut p = captured(100);
    assert_eq!(
        p.apply(Event::Refund { amount: 150 }),
        Err(TransitionError::RefundExceedsCaptured {
            requested: 150,
            remaining: 100
        })
    );
}
