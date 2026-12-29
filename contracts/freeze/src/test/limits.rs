//! What one person cannot do alone.

use super::*;
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    IntoVal,
};

#[test]
fn an_unconfirmed_freeze_can_be_lifted_by_anyone_after_the_window() {
    let w = world();
    let id = w.freeze();
    w.wait(WINDOW - 1);
    refused(w.rules.try_release_expired(&id), Error::NotExpired);
    w.wait(1);
    refused(
        w.rules.try_confirm(&w.two, &id, &hash(&w.env, 2), &false),
        Error::Expired,
    );
    w.env.set_auths(&[]); // nobody signs anything
    w.rules.release_expired(&id);
    w.env.mock_all_auths();
    assert!(w.can_send());
    refused(w.rules.try_release_expired(&id), Error::CaseClosed);
}

#[test]
fn one_officer_cannot_freeze_again_to_get_around_the_window() {
    let w = world();
    let first = w.freeze();
    let again = |who: &Address| w.rules.try_freeze(who, &w.holder, &hash(&w.env, 1));
    // Neither on top of the open case, nor by the other officer.
    refused(again(&w.one), Error::TooSoon);
    refused(again(&w.two), Error::TooSoon);
    w.wait(WINDOW);
    w.rules.release_expired(&first);
    refused(again(&w.one), Error::TooSoon);
    w.wait(COOLDOWN - 1);
    refused(again(&w.one), Error::TooSoon);
    assert!(w.can_send());
    w.wait(1);
    w.freeze();
    assert!(!w.can_send());
}

#[test]
fn two_officers_with_an_order_can_freeze_during_the_cooldown() {
    let w = world();
    let first = w.freeze();
    w.rules.withdraw(&w.one, &first);
    let id = w.freeze_with_order(false);
    assert_eq!(w.rules.case(&id).order, Some(hash(&w.env, 2)));
    assert_eq!(w.rules.case(&id).expires_at, 0);
}

#[test]
fn a_freeze_with_an_order_needs_two_different_officers_who_both_sign() {
    let w = world();
    let (reason, order) = (hash(&w.env, 1), hash(&w.env, 2));
    let with = |second: &Address| {
        w.rules
            .try_freeze_with_order(&w.one, second, &w.holder, &reason, &order, &false)
    };
    refused(with(&w.one), Error::SecondOfficerNeeded);
    refused(with(&w.other), Error::NotAnOfficer);
    // Only the first officer signs.
    let result = w
        .rules
        .mock_auths(&[MockAuth {
            address: &w.one,
            invoke: &MockAuthInvoke {
                contract: &w.rules.address,
                fn_name: "freeze_with_order",
                args: (
                    w.one.clone(),
                    w.two.clone(),
                    w.holder.clone(),
                    reason.clone(),
                    order.clone(),
                    false,
                )
                    .into_val(&w.env),
                sub_invokes: &[],
            },
        }])
        .try_freeze_with_order(&w.one, &w.two, &w.holder, &reason, &order, &false);
    assert!(result.is_err());
    w.env.mock_all_auths();
    assert!(w.can_send());
}

#[test]
fn the_reviewer_cannot_release_a_court_order() {
    let w = world();
    let id = w.freeze();
    w.rules.confirm(&w.two, &id, &hash(&w.env, 2), &true);
    w.rules.appeal(&id, &hash(&w.env, 3));
    w.rules.decide(&id, &false, &hash(&w.env, 4));
    assert!(!w.can_send());
    let case = w.rules.case(&id);
    assert_eq!(case.ending, Ending::Open);
    assert_eq!(case.decision, Some(hash(&w.env, 4)));
    w.rules.release(&w.one, &w.two, &id);
    assert!(w.can_send());
}

#[test]
fn one_officer_cannot_withdraw_a_freeze_that_has_an_order() {
    let w = world();
    let id = w.freeze_with_order(false);
    refused(
        w.rules.try_withdraw(&w.one, &id),
        Error::SecondOfficerNeeded,
    );
    assert!(!w.can_send());
}

#[test]
fn each_holder_is_frozen_on_their_own() {
    let w = world();
    let first = w.freeze();
    // One holder's window and cooldown do not stand in the way of freezing another.
    let second = w.rules.freeze(&w.one, &w.other, &hash(&w.env, 1));
    assert!(!w.admin.authorized(&w.holder) && !w.admin.authorized(&w.other));
    assert_eq!(w.rules.open_cases(&w.holder), 1);
    assert_eq!(w.rules.open_cases(&w.other), 1);

    w.rules.withdraw(&w.one, &first);
    assert!(w.admin.authorized(&w.holder));
    assert!(!w.admin.authorized(&w.other));
    assert_eq!(w.rules.case(&second).ending, Ending::Open);
}
