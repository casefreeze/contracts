//! Applying an open case's freeze again. A deleted trustline cannot be reproduced here, so that
//! part is checked by `scripts/testnet.sh`.

use super::*;

#[test]
fn an_officer_can_apply_an_open_case_again() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.admin.set_authorized(&w.holder, &true); // as if the freeze was lost
    assert!(w.can_send());

    refused(w.rules.try_refreeze(&w.other, &case), Error::NotAnOfficer);
    assert!(w.can_send());
    w.rules.refreeze(&w.one, &case);
    assert!(!w.can_send());
}

#[test]
fn a_lapsed_or_closed_case_cannot_be_applied_again() {
    let w = world();
    let case = w.freeze();
    w.wait(WINDOW);
    refused(w.rules.try_refreeze(&w.one, &case), Error::Expired);
    w.rules.release_expired(&case);
    refused(w.rules.try_refreeze(&w.one, &case), Error::CaseClosed);
    assert!(w.can_send());
}
