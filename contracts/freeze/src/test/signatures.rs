//! Who has to sign an appeal and a decision. The other tests let every signature through.

use super::*;
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    IntoVal, Val,
};

/// Makes `signer` the only one who signs the next call.
fn only(w: &World, signer: &Address, call: &str, args: Vec<Val>) {
    w.env.mock_auths(&[MockAuth {
        address: signer,
        invoke: &MockAuthInvoke {
            contract: &w.rules.address,
            fn_name: call,
            args,
            sub_invokes: &[],
        },
    }]);
}

#[test]
fn only_the_holder_can_appeal() {
    let w = world();
    let case = w.freeze();
    let appeal = hash(&w.env, 3);
    let args: Vec<Val> = (case, appeal.clone()).into_val(&w.env);

    for stranger in [&w.other, &w.one] {
        only(&w, stranger, "appeal", args.clone());
        assert!(w.rules.try_appeal(&case, &appeal).is_err());
    }
    assert_eq!(w.rules.case(&case).appeal, None);

    only(&w, &w.holder, "appeal", args);
    w.rules.appeal(&case, &appeal);
    assert_eq!(w.rules.case(&case).appeal, Some(appeal));
}

#[test]
fn a_hold_needs_the_issuers_own_signature() {
    let w = world();
    w.freeze();
    let reason = hash(&w.env, 5);
    let args: Vec<Val> = (w.issuer.clone(), w.holder.clone(), reason.clone()).into_val(&w.env);

    for stranger in [&w.one, &w.holder] {
        only(&w, stranger, "hold", args.clone());
        assert!(w.rules.try_hold(&w.issuer, &w.holder, &reason).is_err());
    }
    assert_eq!(w.rules.held(&w.holder), None);

    // The issuer is an account here, which cannot be mocked by itself: see who the call asked.
    w.env.mock_all_auths();
    w.rules.hold(&w.issuer, &w.holder, &reason);
    assert_eq!(w.env.auths()[0].0, w.issuer);
}

#[test]
fn only_the_reviewer_can_decide() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.rules.appeal(&case, &hash(&w.env, 3));
    let decision = hash(&w.env, 4);
    let args: Vec<Val> = (case, false, decision.clone()).into_val(&w.env);

    for stranger in [&w.holder, &w.one, &w.other] {
        only(&w, stranger, "decide", args.clone());
        assert!(w.rules.try_decide(&case, &false, &decision).is_err());
    }
    assert_eq!(w.rules.case(&case).ending, Ending::Open);

    only(&w, &w.reviewer, "decide", args);
    w.rules.decide(&case, &false, &decision);
    assert_eq!(w.rules.case(&case).ending, Ending::AppealAccepted);
}
