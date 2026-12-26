//! Replacing officers.

use super::*;
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    IntoVal, Val,
};

#[test]
fn a_replaced_officer_can_do_nothing_and_the_new_one_can() {
    let w = world();
    let three = Address::generate(&w.env);
    let list = vec![&w.env, w.one.clone(), three.clone()];
    w.rules.rotate_officers(&w.one, &w.two, &list);
    assert_eq!(w.rules.config().officers, list);

    let reason = hash(&w.env, 1);
    refused(
        w.rules.try_freeze(&w.two, &w.holder, &reason),
        Error::NotAnOfficer,
    );
    let case = w.rules.freeze(&three, &w.holder, &reason);
    refused(
        w.rules.try_release(&w.one, &w.two, &case),
        Error::NotAnOfficer,
    );
    w.rules.release(&w.one, &three, &case);
    assert!(w.can_send());
}

#[test]
fn nothing_else_in_the_setup_changes() {
    let w = world();
    let before = w.rules.config();
    let list = vec![&w.env, w.two.clone(), Address::generate(&w.env)];
    w.rules.rotate_officers(&w.one, &w.two, &list);
    let after = w.rules.config();
    assert_eq!(after.token, before.token);
    assert_eq!(after.reviewer, before.reviewer);
    assert_eq!(
        (after.emergency_window, after.cooldown, after.notice),
        (WINDOW, COOLDOWN, NOTICE)
    );
}

#[test]
fn open_cases_carry_on_under_the_new_officers() {
    let w = world();
    let (three, four) = (Address::generate(&w.env), Address::generate(&w.env));
    let case = w.freeze();
    w.rules
        .rotate_officers(&w.one, &w.two, &vec![&w.env, three.clone(), four.clone()]);
    assert!(!w.can_send());

    // The officer who opened it is gone, and the freeze still needs somebody else's order in time.
    assert_eq!(w.rules.case(&case).opened_by, w.one);
    w.rules.confirm(&three, &case, &hash(&w.env, 2), &false);
    w.wait(WINDOW);
    refused(w.rules.try_release_expired(&case), Error::NotExpired);
    w.rules.release(&three, &four, &case);
    assert!(w.can_send());
}

#[test]
fn a_new_officer_does_not_get_around_the_cooldown() {
    let w = world();
    let three = Address::generate(&w.env);
    let case = w.freeze();
    w.wait(WINDOW);
    w.rules.release_expired(&case);
    w.rules
        .rotate_officers(&w.one, &w.two, &vec![&w.env, w.two.clone(), three.clone()]);
    refused(
        w.rules.try_freeze(&three, &w.holder, &hash(&w.env, 1)),
        Error::TooSoon,
    );
}

#[test]
fn a_list_that_breaks_the_rules_is_refused() {
    let w = world();
    let three = Address::generate(&w.env);
    let before = w.rules.config().officers;
    for bad in [
        vec![&w.env],
        vec![&w.env, w.one.clone()],
        vec![&w.env, w.one.clone(), w.one.clone()],
        vec![&w.env, w.one.clone(), three.clone(), w.one.clone()],
        vec![&w.env, w.one.clone(), three, w.reviewer.clone()],
    ] {
        refused(
            w.rules.try_rotate_officers(&w.one, &w.two, &bad),
            Error::BadSetup,
        );
    }
    assert_eq!(w.rules.config().officers, before);
}

#[test]
fn one_officer_or_a_stranger_cannot_change_the_list() {
    let w = world();
    let list = vec![&w.env, w.one.clone(), w.other.clone()];
    refused(
        w.rules.try_rotate_officers(&w.one, &w.one, &list),
        Error::SecondOfficerNeeded,
    );
    refused(
        w.rules.try_rotate_officers(&w.one, &w.other, &list),
        Error::NotAnOfficer,
    );
}

#[test]
fn two_officers_the_reviewer_and_the_new_officer_must_all_sign() {
    let w = world();
    let three = Address::generate(&w.env);
    let list = vec![&w.env, w.one.clone(), three.clone()];
    let args: Vec<Val> = (w.one.clone(), w.two.clone(), list.clone()).into_val(&w.env);
    let invoke = MockAuthInvoke {
        contract: &w.rules.address,
        fn_name: "rotate_officers",
        args,
        sub_invokes: &[],
    };
    let everyone = [&w.one, &w.two, &w.reviewer, &three];
    let signed_by = |signers: &[&Address]| {
        let auths: std::vec::Vec<MockAuth> = signers
            .iter()
            .map(|&address| MockAuth {
                address,
                invoke: &invoke,
            })
            .collect();
        w.env.mock_auths(&auths);
        w.rules.try_rotate_officers(&w.one, &w.two, &list).is_ok()
    };

    for absent in everyone {
        let rest: std::vec::Vec<&Address> = everyone.into_iter().filter(|&a| a != absent).collect();
        assert!(!signed_by(&rest));
    }
    assert!(signed_by(&everyone));
    assert_eq!(w.rules.config().officers, list);
}

#[test]
fn removing_an_officer_needs_no_signature_from_anyone_new() {
    let w = world();
    let three = Address::generate(&w.env);
    let all = vec![&w.env, w.one.clone(), w.two.clone(), three.clone()];
    w.rules.rotate_officers(&w.one, &w.two, &all);
    // Two's key is lost. The other two and the reviewer are enough.
    let left = vec![&w.env, w.one.clone(), three.clone()];
    w.rules.rotate_officers(&w.one, &three, &left);
    assert_eq!(w.rules.config().officers, left);
}
