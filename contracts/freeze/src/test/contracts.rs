//! A holder that is a contract, such as a smart wallet or a vault. It has no trustline and no offers:
//! the asset contract keeps its balance and its flag.

use super::*;
use test_holder::{Holder, HolderClient};

/// The world with a contract as the holder, with 100 tokens.
fn held() -> World {
    let mut w = world();
    w.holder = w.env.register(Holder, ());
    w.admin.mint(&w.holder, &100);
    w
}

fn holder(w: &World) -> HolderClient<'static> {
    HolderClient::new(&w.env, &w.holder)
}

fn sends(w: &World) -> bool {
    holder(w).try_send(&w.token.address, &w.other, &1).is_ok()
}

#[test]
fn a_frozen_contract_can_neither_send_nor_receive() {
    let w = held();
    w.admin.mint(&w.other, &5);
    assert!(sends(&w));
    let case = w.freeze_with_order(false);
    assert!(!sends(&w));
    assert!(w.token.try_transfer(&w.other, &w.holder, &1).is_err());
    assert!(!w.rules.bypassed(&w.holder));

    w.rules.release(&w.one, &w.two, &case);
    assert!(sends(&w));
    w.token.transfer(&w.other, &w.holder, &1);
}

#[test]
fn a_contract_appeals_through_its_own_code() {
    let w = held();
    let case = w.freeze_with_order(false);
    // From here on nothing is approved by the test: only the contract itself can appeal for itself.
    w.env.set_auths(&[]);
    assert!(w.rules.try_appeal(&case, &hash(&w.env, 3)).is_err());
    holder(&w).appeal_to(&w.rules.address, &case, &hash(&w.env, 3));
    assert_eq!(w.rules.case(&case).appeal, Some(hash(&w.env, 3)));

    w.env.mock_all_auths();
    w.rules.decide(&case, &false, &hash(&w.env, 4));
    assert!(sends(&w));
}

#[test]
fn tokens_can_be_taken_back_from_a_contract() {
    let w = held();
    let case = w.freeze_with_order(false);
    w.wait(NOTICE);
    w.rules.clawback(&w.one, &w.two, &case, &40);
    assert_eq!(w.token.balance(&w.holder), 60);
    assert!(!sends(&w));
}
