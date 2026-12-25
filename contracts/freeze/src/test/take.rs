//! Taking tokens back: what has to be true first.

use super::*;

#[test]
fn nothing_is_taken_without_an_order() {
    let w = world();
    let case = w.freeze();
    w.wait(NOTICE);
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &10),
        Error::NoOrder,
    );
    assert_eq!(w.token.balance(&w.holder), 100);
}

#[test]
fn nothing_is_taken_before_the_notice_ends() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.wait(NOTICE - 1);
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &10),
        Error::NoticeRunning,
    );
    w.wait(1);
    w.rules.clawback(&w.one, &w.two, &case, &10);
    w.rules.clawback(&w.one, &w.two, &case, &5);
    assert_eq!(w.token.balance(&w.holder), 85);
    assert_eq!(w.rules.case(&case).taken, 15);
    assert!(!w.can_send());
}

#[test]
fn the_notice_starts_when_the_order_is_attached() {
    let w = world();
    let case = w.freeze();
    w.wait(NOTICE);
    w.rules.confirm(&w.two, &case, &hash(&w.env, 2), &false);
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &10),
        Error::NoticeRunning,
    );
}

#[test]
fn an_unanswered_appeal_stops_it() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.rules.appeal(&case, &hash(&w.env, 3));
    w.wait(NOTICE);
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &10),
        Error::AppealPending,
    );
    w.rules.decide(&case, &true, &hash(&w.env, 4));
    w.rules.clawback(&w.one, &w.two, &case, &10);
    assert_eq!(w.token.balance(&w.holder), 90);
}

#[test]
fn an_appeal_does_not_stop_a_court_order_but_the_notice_still_applies() {
    let w = world();
    let case = w.freeze_with_order(true);
    w.rules.appeal(&case, &hash(&w.env, 3));
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &10),
        Error::NoticeRunning,
    );
    w.wait(NOTICE);
    w.rules.clawback(&w.one, &w.two, &case, &10);
    assert_eq!(w.token.balance(&w.holder), 90);
}

#[test]
fn one_officer_cannot_take_tokens() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.wait(NOTICE);
    refused(
        w.rules.try_clawback(&w.one, &w.one, &case, &10),
        Error::SecondOfficerNeeded,
    );
}

#[test]
fn a_bad_amount_or_a_closed_case_takes_nothing() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.wait(NOTICE);
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &0),
        Error::BadAmount,
    );
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &101),
        Error::TokenRefused,
    );
    assert_eq!(w.rules.case(&case).taken, 0);
    w.rules.release(&w.one, &w.two, &case);
    refused(
        w.rules.try_clawback(&w.one, &w.two, &case, &10),
        Error::CaseClosed,
    );
    assert_eq!(w.token.balance(&w.holder), 100);
}
