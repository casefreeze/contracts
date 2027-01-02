//! The issuer's hold: a stop it made for its own reason, which closing a case must not undo at once.

use super::*;

/// The issuer says it has also stopped the holder.
fn hold(w: &World) {
    w.rules.hold(&w.issuer, &w.holder, &hash(&w.env, 5));
}

/// A case with a hold on its holder, then closed by two officers.
fn released_but_held(w: &World) {
    let case = w.freeze_with_order(false);
    hold(w);
    w.rules.release(&w.one, &w.two, &case);
}

#[test]
fn closing_the_last_case_does_not_undo_a_held_stop() {
    let w = world();
    released_but_held(&w);

    assert!(!w.can_send());
    assert_eq!(w.rules.open_cases(&w.holder), 0);
    let expected = Hold {
        reason: hash(&w.env, 5),
        until: WINDOW,
    };
    assert_eq!(w.rules.held(&w.holder), Some(expected));

    w.wait(WINDOW - 1);
    refused(w.rules.try_release_held(&w.holder), Error::NotExpired);
    assert!(!w.can_send());
    w.wait(1);
    w.rules.release_held(&w.holder);
    assert!(w.can_send());
    assert_eq!(w.rules.held(&w.holder), None);
    refused(w.rules.try_release_held(&w.holder), Error::NoHold);
}

#[test]
fn only_the_issuer_holds_and_only_under_a_case() {
    let w = world();
    let reason = hash(&w.env, 5);
    refused(
        w.rules.try_hold(&w.issuer, &w.holder, &reason),
        Error::NoOpenCase,
    );
    w.freeze();
    refused(
        w.rules.try_hold(&w.one, &w.holder, &reason),
        Error::NotTheIssuer,
    );
    assert_eq!(w.rules.held(&w.holder), None);
}

#[test]
fn a_holds_time_starts_when_the_last_case_closes() {
    let w = world();
    let first = w.freeze_with_order(false);
    let second = w.freeze_with_order(true);
    hold(&w);

    w.wait(WINDOW * 3);
    w.rules.release(&w.one, &w.two, &first);
    assert_eq!(w.rules.held(&w.holder).unwrap().until, 0);
    refused(w.rules.try_release_held(&w.holder), Error::CasesOpen);

    w.wait(WINDOW * 3);
    w.rules.release(&w.one, &w.two, &second);
    assert_eq!(w.rules.held(&w.holder).unwrap().until, WINDOW * 7);
}

#[test]
fn one_officer_cannot_end_a_hold_by_opening_a_case_and_taking_it_back() {
    let w = world();
    released_but_held(&w);

    let next = w.freeze();
    w.rules.withdraw(&w.one, &next);
    assert!(!w.can_send());
    assert!(w.rules.held(&w.holder).is_some());
}

#[test]
fn a_case_closed_after_the_hold_is_over_frees_the_holder() {
    let w = world();
    released_but_held(&w);
    w.wait(WINDOW);

    let next = w.freeze_with_order(false);
    w.rules.release(&w.one, &w.two, &next);
    assert!(w.can_send());
    assert_eq!(w.rules.held(&w.holder), None);
}

#[test]
fn the_role_is_not_handed_back_while_a_hold_is_pending() {
    let w = world();
    let new_admin = w.issuer.clone();
    let case = w.freeze_with_order(false);
    hold(&w);
    hold(&w); // a second reason for the same holder is still one hold
    w.rules.release(&w.one, &w.two, &case);
    let hand_back = || w.rules.try_hand_back(&w.one, &w.two, &new_admin);

    refused(hand_back(), Error::HoldsPending);
    w.wait(WINDOW);
    refused(hand_back(), Error::HoldsPending);
    w.rules.release_held(&w.holder);
    assert!(hand_back().is_ok());
}
