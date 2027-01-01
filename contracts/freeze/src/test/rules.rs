//! Freezing, confirming, appealing and releasing.

use super::*;
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    IntoVal,
};

#[test]
fn a_freeze_stops_transfers_and_leaves_a_case() {
    let w = world();
    assert!(w.can_send());
    let id = w.freeze();
    assert!(!w.can_send());
    let case = w.rules.case(&id);
    assert_eq!(case.reason, hash(&w.env, 1));
    assert_eq!(case.holder, w.holder);
    assert_eq!(w.rules.open_cases(&w.holder), 1);
}

#[test]
fn only_officers_can_freeze_and_only_with_their_signature() {
    let w = world();
    refused(
        w.rules.try_freeze(&w.other, &w.holder, &hash(&w.env, 1)),
        Error::NotAnOfficer,
    );
    // Signed by a stranger while naming a real officer.
    let reason = hash(&w.env, 1);
    let result = w
        .rules
        .mock_auths(&[MockAuth {
            address: &w.other,
            invoke: &MockAuthInvoke {
                contract: &w.rules.address,
                fn_name: "freeze",
                args: (w.one.clone(), w.holder.clone(), reason.clone()).into_val(&w.env),
                sub_invokes: &[],
            },
        }])
        .try_freeze(&w.one, &w.holder, &reason);
    assert!(result.is_err());
    w.env.mock_all_auths();
    assert!(w.can_send());
}

#[test]
fn an_order_needs_a_second_officer_and_then_does_not_expire() {
    let w = world();
    let id = w.freeze();
    refused(
        w.rules.try_confirm(&w.one, &id, &hash(&w.env, 2), &false),
        Error::SecondOfficerNeeded,
    );
    w.rules.confirm(&w.two, &id, &hash(&w.env, 2), &false);
    assert_eq!(w.rules.case(&id).expires_at, 0);
    w.wait(WINDOW * 100);
    refused(w.rules.try_release_expired(&id), Error::NotExpired);
    assert!(!w.can_send());
    // One officer cannot lift an ordered freeze alone.
    refused(
        w.rules.try_release(&w.one, &w.one, &id),
        Error::SecondOfficerNeeded,
    );
    refused(
        w.rules.try_release(&w.one, &w.other, &id),
        Error::NotAnOfficer,
    );
    w.rules.release(&w.one, &w.two, &id);
    assert!(w.can_send());
}

#[test]
fn one_officer_can_withdraw_a_freeze_that_has_no_order() {
    let w = world();
    let id = w.freeze();
    refused(w.rules.try_withdraw(&w.other, &id), Error::NotAnOfficer);
    w.rules.withdraw(&w.two, &id);
    assert!(w.can_send());
}

#[test]
fn an_appeal_that_is_accepted_releases_the_holder() {
    let w = world();
    let id = w.freeze_with_order(false);
    refused(
        w.rules.try_decide(&id, &false, &hash(&w.env, 4)),
        Error::NoAppeal,
    );
    w.rules.appeal(&id, &hash(&w.env, 3));
    refused(
        w.rules.try_appeal(&id, &hash(&w.env, 3)),
        Error::AlreadyAppealed,
    );
    w.rules.decide(&id, &false, &hash(&w.env, 4));
    assert!(w.can_send());
    assert_eq!(w.rules.case(&id).decision, Some(hash(&w.env, 4)));
}

#[test]
fn an_appeal_that_is_refused_keeps_the_freeze() {
    let w = world();
    let id = w.freeze_with_order(false);
    w.rules.appeal(&id, &hash(&w.env, 3));
    w.rules.decide(&id, &true, &hash(&w.env, 4));
    assert!(!w.can_send());
    refused(
        w.rules.try_decide(&id, &false, &hash(&w.env, 4)),
        Error::AlreadyDecided,
    );
}

#[test]
fn closing_one_case_does_not_unfreeze_while_another_is_open() {
    let w = world();
    let first = w.freeze();
    w.freeze_with_order(true);
    w.wait(WINDOW);
    w.rules.release_expired(&first);
    assert!(!w.can_send());
    assert_eq!(w.rules.open_cases(&w.holder), 1);
}

#[test]
fn someone_frozen_outside_the_rules_cannot_be_released_through_them() {
    let w = world();
    w.admin.set_authorized(&w.holder, &false); // as if done around the contract
    refused(
        w.rules.try_freeze(&w.one, &w.holder, &hash(&w.env, 1)),
        Error::AlreadyFrozenOutside,
    );
}

#[test]
fn going_around_the_rules_shows_up() {
    let w = world();
    // Being able to send is only going around the rules when there is a case.
    assert!(!w.rules.bypassed(&w.holder));
    w.freeze();
    assert!(!w.rules.bypassed(&w.holder));
    w.admin.set_authorized(&w.holder, &true); // as if done around the contract
    assert!(w.rules.bypassed(&w.holder));
}

#[test]
fn a_bad_setup_is_refused() {
    let env = Env::default();
    let (a, b) = (Address::generate(&env), Address::generate(&env));
    let c = Address::generate(&env);
    let pair = vec![&env, a.clone(), b.clone()];
    let made = |officers, reviewer, window, cooldown, answer| {
        let token = Address::generate(&env);
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            env.register(
                CaseFreeze,
                (token, officers, reviewer, window, cooldown, answer),
            )
        }))
        .is_ok()
    };
    // Without this one, the refusals below could all be failing for another reason.
    assert!(made(pair.clone(), c.clone(), WINDOW, COOLDOWN, ANSWER));

    let one = vec![&env, a.clone()];
    let twice = vec![&env, a.clone(), a.clone()];
    assert!(!made(one, b.clone(), WINDOW, COOLDOWN, ANSWER));
    assert!(!made(twice, b.clone(), WINDOW, COOLDOWN, ANSWER));
    assert!(!made(pair.clone(), a.clone(), WINDOW, COOLDOWN, ANSWER));
    assert!(!made(pair.clone(), c.clone(), 0, COOLDOWN, ANSWER));
    assert!(!made(pair.clone(), c.clone(), WINDOW, 0, ANSWER));
    assert!(!made(pair, c, WINDOW, COOLDOWN, 0));
}

/// Releasing a case unfreezes its holder when no other case is open, and a closed case is not counted
/// as open. So a call that accepted one could lift a freeze it has nothing to do with.
#[test]
fn a_closed_case_cannot_be_used_to_lift_another_freeze() {
    let w = world();
    let closed = w.freeze_with_order(false);
    w.rules.appeal(&closed, &hash(&w.env, 3));
    w.rules.release(&w.one, &w.two, &closed);
    w.freeze_with_order(true);
    w.wait(ANSWER);

    refused(
        w.rules.try_release(&w.one, &w.two, &closed),
        Error::CaseClosed,
    );
    refused(w.rules.try_withdraw(&w.one, &closed), Error::CaseClosed);
    refused(
        w.rules.try_decide(&closed, &false, &hash(&w.env, 4)),
        Error::CaseClosed,
    );
    w.env.set_auths(&[]); // the last one needs no signature at all
    refused(w.rules.try_release_unanswered(&closed), Error::CaseClosed);
    w.env.mock_all_auths();

    assert!(!w.can_send());
    assert_eq!(w.rules.open_cases(&w.holder), 1);
}
