//! What a holder's appeal is worth: officers cannot simply start again.

use super::*;

impl World {
    fn appeal(&self, case: u64) {
        self.rules.appeal(&case, &hash(&self.env, 3));
    }
    fn answer(&self, case: u64, upheld: bool) {
        self.rules.decide(&case, &upheld, &hash(&self.env, 4));
    }
    /// Two officers cannot freeze the holder with an order that is not from a court.
    fn order_refused(&self, why: Error) {
        refused(
            self.rules.try_freeze_with_order(
                &self.one,
                &self.two,
                &self.holder,
                &hash(&self.env, 1),
                &hash(&self.env, 2),
                &false,
            ),
            why,
        );
    }
    /// Neither one officer nor two can freeze the holder without a court.
    fn cannot_freeze(&self, why: Error) {
        self.order_refused(why);
        let reason = hash(&self.env, 1);
        refused(self.rules.try_freeze(&self.one, &self.holder, &reason), why);
    }
}

#[test]
fn a_won_appeal_cannot_be_undone_with_a_new_case() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.appeal(case);
    w.answer(case, false);
    w.cannot_freeze(Error::Cleared);
    w.wait(COOLDOWN - 1);
    w.cannot_freeze(Error::Cleared);
    assert!(w.can_send());
    w.wait(1);
    w.freeze_with_order(false);
    assert!(!w.can_send());
}

#[test]
fn a_court_order_can_freeze_somebody_who_won_an_appeal() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.appeal(case);
    w.answer(case, false);
    w.freeze_with_order(true);
    assert!(!w.can_send());
}

#[test]
fn a_second_case_cannot_outlast_the_appeal() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.appeal(case);
    w.cannot_freeze(Error::AlreadyOpen);
    w.answer(case, false);
    assert!(w.can_send());
}

#[test]
fn releasing_before_the_answer_does_not_let_officers_start_again() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.appeal(case);
    w.rules.release(&w.one, &w.two, &case);
    w.cannot_freeze(Error::Cleared);
}

#[test]
fn a_refused_appeal_does_not_protect_the_holder() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.appeal(case);
    w.answer(case, true);
    w.rules.release(&w.one, &w.two, &case);
    w.freeze_with_order(false);
    assert!(!w.can_send());
}

#[test]
fn a_case_that_turns_out_to_be_from_a_court_leaves_room_for_another() {
    let w = world();
    let first = w.freeze();
    w.rules.confirm(&w.two, &first, &hash(&w.env, 2), &true);
    let second = w.freeze_with_order(false);
    w.appeal(second);
    w.answer(second, false);
    assert!(!w.can_send()); // the court order still stands
    w.rules.release(&w.one, &w.two, &first);
    assert!(w.can_send());
    // The court's case did not wipe out what the holder won.
    w.order_refused(Error::Cleared);
}

#[test]
fn a_freeze_that_ran_out_does_not_stand_in_the_way_of_an_order() {
    let w = world();
    let first = w.freeze();
    w.order_refused(Error::AlreadyOpen);
    w.wait(WINDOW);
    let second = w.freeze_with_order(false);
    assert_eq!(w.rules.case(&first).ending, Ending::Expired);
    assert_eq!(w.rules.case(&second).ending, Ending::Open);
    assert_eq!(w.rules.open_cases(&w.holder), 1);
    assert!(!w.can_send());
}

#[test]
fn one_officer_cannot_protect_a_holder() {
    let w = world();
    // Withdrawn by the officer who opened it, run out, and released by two: none had an order.
    let withdrawn = w.freeze();
    w.appeal(withdrawn);
    w.rules.withdraw(&w.one, &withdrawn);
    let ran_out = w.freeze_with_order(false);
    w.rules.release(&w.one, &w.two, &ran_out);

    w.wait(WINDOW + COOLDOWN);
    let lapsed = w.freeze();
    w.appeal(lapsed);
    w.wait(WINDOW);
    let after_lapse = w.freeze_with_order(false);
    assert_eq!(w.rules.case(&lapsed).ending, Ending::Expired);
    w.rules.release(&w.one, &w.two, &after_lapse);

    w.wait(WINDOW + COOLDOWN);
    let released = w.freeze();
    w.appeal(released);
    w.rules.release(&w.one, &w.two, &released);
    w.freeze_with_order(false);
    assert!(!w.can_send());
}
