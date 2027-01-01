//! What a case records about itself, and how long it stays stored.

use super::*;
use crate::cases::KEEP_FOR;
use soroban_sdk::testutils::storage::{Instance as _, Persistent as _};

const DAY: u32 = 17_280;

impl World {
    /// Ledgers left before the case would be archived.
    fn kept_for(&self, case: u64) -> u32 {
        self.env.as_contract(&self.rules.address, || {
            self.env.storage().persistent().get_ttl(&Key::Case(case))
        })
    }
    fn pass_days(&self, days: u32) {
        self.env
            .ledger()
            .with_mut(|l| l.sequence_number += days * DAY);
    }
}

#[test]
fn each_way_of_closing_is_recorded_with_its_time() {
    let w = world();
    w.wait(10);

    let expired = w.freeze_with_order(false);
    w.rules.release(&w.one, &w.two, &expired);
    let released = w.rules.case(&expired);
    assert_eq!(released.ending, Ending::Released);
    assert_eq!((released.opened_at, released.closed_at), (10, 10));

    let lapsed = w.freeze();
    assert_eq!(w.rules.case(&lapsed).closed_at, 0);
    w.wait(WINDOW);
    w.rules.release_expired(&lapsed);
    let case = w.rules.case(&lapsed);
    assert_eq!(case.ending, Ending::Expired);
    assert_eq!((case.opened_at, case.closed_at), (10, 10 + WINDOW));

    w.wait(COOLDOWN);
    let withdrawn = w.freeze();
    w.rules.withdraw(&w.one, &withdrawn);
    assert_eq!(w.rules.case(&withdrawn).ending, Ending::Withdrawn);

    let appealed = w.freeze_with_order(false);
    w.wait(5);
    w.rules.appeal(&appealed, &hash(&w.env, 3));
    w.wait(5);
    w.rules.decide(&appealed, &false, &hash(&w.env, 4));
    let case = w.rules.case(&appealed);
    assert_eq!(case.ending, Ending::AppealAccepted);
    assert_eq!(case.closed_at - case.appealed_at, 5);
}

#[test]
fn anyone_can_read_the_setup() {
    let w = world();
    w.env.set_auths(&[]); // nobody signs
    let config = w.rules.config();
    assert_eq!(config.token, w.token.address);
    assert_eq!(config.officers, vec![&w.env, w.one.clone(), w.two.clone()]);
    assert_eq!(config.reviewer, w.reviewer);
    assert_eq!(
        (config.emergency_window, config.cooldown, config.answer_time),
        (WINDOW, COOLDOWN, ANSWER)
    );
}

#[test]
fn cases_are_counted_so_they_can_all_be_read() {
    let w = world();
    assert_eq!(w.rules.case_count(), 0);
    w.freeze_with_order(false);
    w.freeze_with_order(true);
    assert_eq!(w.rules.case_count(), 2);
}

#[test]
fn a_change_keeps_the_case_and_anyone_can_renew_it() {
    let w = world();
    let case = w.freeze_with_order(false);
    assert_eq!(w.kept_for(case), KEEP_FOR);

    w.pass_days(40);
    assert_eq!(w.kept_for(case), KEEP_FOR - 40 * DAY);
    w.env.set_auths(&[]); // nobody signs
    w.rules.keep_alive(&case);
    assert_eq!(w.kept_for(case), KEEP_FOR);
}

#[test]
fn everything_a_case_relies_on_is_kept() {
    let w = world();
    let case = w.freeze();
    // The case, what is remembered about its holder, and the contract itself.
    let kept = || {
        w.env.as_contract(&w.rules.address, || {
            let storage = w.env.storage();
            [
                storage.persistent().get_ttl(&Key::Case(case)),
                storage
                    .persistent()
                    .get_ttl(&Key::Standing(w.holder.clone())),
                storage.instance().get_ttl(),
            ]
        })
    };
    assert_eq!(kept(), [KEEP_FOR; 3]);
    let blocked = w.env.as_contract(&w.rules.address, || {
        let key = Key::BlockedUntil(w.holder.clone());
        w.env.storage().persistent().get_ttl(&key)
    });
    assert_eq!(blocked, KEEP_FOR);

    w.pass_days(40);
    w.rules.keep_alive(&case);
    assert_eq!(kept(), [KEEP_FOR; 3]);
}

// The tests below pass more time than a case is kept, so it has been archived. The test network
// here brings an archived entry back when a call touches it, as Stellar does since protocol 23.

#[test]
fn renewing_early_changes_nothing() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.pass_days(29);
    w.rules.keep_alive(&case);
    assert_eq!(w.kept_for(case), KEEP_FOR - 29 * DAY);

    w.pass_days(2);
    w.rules.keep_alive(&case);
    assert_eq!(w.kept_for(case), KEEP_FOR);
}

#[test]
fn an_archived_case_reads_the_same_and_stays_in_force() {
    let w = world();
    let case = w.freeze_with_order(false);
    let before = w.rules.case(&case);
    w.pass_days(91);

    assert_eq!(w.rules.case(&case), before);
    assert_eq!(w.rules.case_count(), 1);
    assert_eq!(w.rules.open_cases(&w.holder), 1);
    assert!(!w.can_send());
    let order = hash(&w.env, 2);
    refused(
        w.rules
            .try_freeze_with_order(&w.one, &w.two, &w.holder, &order, &order, &false),
        Error::AlreadyOpen,
    );

    w.rules.release(&w.one, &w.two, &case);
    assert_eq!(w.rules.open_cases(&w.holder), 0);
    assert!(w.can_send());
}

#[test]
fn an_archived_protection_still_protects_the_holder() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.rules.appeal(&case, &hash(&w.env, 3));
    w.rules.decide(&case, &false, &hash(&w.env, 4));
    w.pass_days(91); // the clock that ends the protection has not moved

    let order = hash(&w.env, 2);
    refused(
        w.rules
            .try_freeze_with_order(&w.one, &w.two, &w.holder, &order, &order, &false),
        Error::Cleared,
    );
}

#[test]
fn anyone_can_bring_an_archived_case_back_for_the_full_time() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.pass_days(91);
    w.env.set_auths(&[]); // nobody signs
    w.rules.keep_alive(&case);
    assert_eq!(w.kept_for(case), KEEP_FOR);
}
