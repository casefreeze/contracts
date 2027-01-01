//! Giving the admin role back.

use super::*;
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    IntoVal, Val,
};

#[test]
fn the_role_goes_back_only_when_every_case_is_closed() {
    let w = world();
    let new_admin = w.issuer.clone();
    let first = w.freeze_with_order(false);
    let second = w.freeze_with_order(true);
    let hand_back = || w.rules.try_hand_back(&w.one, &w.two, &new_admin);

    refused(hand_back(), Error::CasesOpen);
    w.rules.release(&w.one, &w.two, &first);
    refused(hand_back(), Error::CasesOpen);
    w.rules.release(&w.one, &w.two, &second);
    assert!(hand_back().is_ok());

    assert_eq!(w.admin.admin(), new_admin);
    // The contract can no longer freeze anyone.
    assert!(w
        .rules
        .try_freeze(&w.one, &w.holder, &hash(&w.env, 1))
        .is_err());
    assert!(w.can_send());
}

#[test]
fn an_expired_freeze_still_counts_until_someone_lifts_it() {
    let w = world();
    let new_admin = w.issuer.clone();
    let case = w.freeze();
    w.wait(WINDOW);
    refused(
        w.rules.try_hand_back(&w.one, &w.two, &new_admin),
        Error::CasesOpen,
    );
    w.rules.release_expired(&case);
    w.rules.hand_back(&w.one, &w.two, &new_admin);
    assert_eq!(w.admin.admin(), new_admin);
}

#[test]
fn handing_back_needs_two_officers_and_the_reviewer_to_sign() {
    let w = world();
    let new_admin = w.issuer.clone();
    let args: Vec<Val> = (w.one.clone(), w.two.clone(), new_admin.clone()).into_val(&w.env);
    let invoke = MockAuthInvoke {
        contract: &w.rules.address,
        fn_name: "hand_back",
        args,
        sub_invokes: &[],
    };
    let signed_by = |signers: &[&Address]| {
        let auths: std::vec::Vec<MockAuth> = signers
            .iter()
            .map(|&address| MockAuth {
                address,
                invoke: &invoke,
            })
            .collect();
        w.env.mock_auths(&auths);
        w.rules.try_hand_back(&w.one, &w.two, &new_admin).is_ok()
    };

    assert!(!signed_by(&[&w.one, &w.two]));
    assert!(!signed_by(&[&w.one, &w.reviewer]));
    assert!(!signed_by(&[&w.two, &w.reviewer]));
    assert!(signed_by(&[&w.one, &w.two, &w.reviewer]));
    assert_eq!(w.admin.admin(), new_admin);
}

#[test]
fn the_role_goes_back_only_to_the_issuer() {
    let w = world();
    let hand_back = |to: &Address| w.rules.try_hand_back(&w.one, &w.two, to);
    let elsewhere = w
        .env
        .register_stellar_asset_contract_v2(Address::generate(&w.env));
    // The issuer of another asset, an officer, the holder, the token and this contract itself.
    for wrong in [
        &elsewhere.issuer().address(),
        &w.one,
        &w.holder,
        &w.token.address,
        &w.rules.address,
    ] {
        refused(hand_back(wrong), Error::NotTheIssuer);
    }
    assert_eq!(w.admin.admin(), w.rules.address);
    assert!(hand_back(&w.issuer).is_ok());
    assert_eq!(w.admin.admin(), w.issuer);
}
