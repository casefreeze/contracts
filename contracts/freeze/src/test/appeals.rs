//! What a holder's appeal is worth: officers cannot simply start again, and the reviewer cannot
//! simply stay silent.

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
fn confirming_a_case_does_not_make_room_for_a_second_one() {
    let w = world();
    let case = w.freeze();
    w.rules.confirm(&w.two, &case, &hash(&w.env, 2), &false);
    w.order_refused(Error::AlreadyOpen);
}

#[test]
fn a_court_case_closing_does_not_make_room_for_a_second_one() {
    let w = world();
    w.freeze_with_order(false);
    let court = w.freeze_with_order(true);
    w.rules.release(&w.one, &w.two, &court);
    w.order_refused(Error::AlreadyOpen);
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
fn an_appeal_with_no_answer_in_time_releases_the_holder() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.wait(ANSWER * 2);
    refused(w.rules.try_release_unanswered(&case), Error::AnswerNotLate);
    w.appeal(case);
    w.wait(ANSWER - 1);
    refused(w.rules.try_release_unanswered(&case), Error::AnswerNotLate);
    w.wait(1);
    w.env.set_auths(&[]); // nobody signs anything
    w.rules.release_unanswered(&case);
    w.env.mock_all_auths();
    assert_eq!(w.rules.case(&case).ending, Ending::Unanswered);
    assert!(w.can_send());
    w.cannot_freeze(Error::Cleared);
}

#[test]
fn a_late_answer_can_only_be_in_favour_of_the_holder() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.appeal(case);
    w.wait(ANSWER);
    refused(
        w.rules.try_decide(&case, &true, &hash(&w.env, 4)),
        Error::AnswerTooLate,
    );
    refused(w.rules.try_refreeze(&w.one, &case), Error::Expired);
    w.answer(case, false);
    assert_eq!(w.rules.case(&case).ending, Ending::AppealAccepted);
    assert!(w.can_send());
}

#[test]
fn an_answered_appeal_is_never_late() {
    let w = world();
    let case = w.freeze_with_order(false);
    w.appeal(case);
    w.answer(case, true);
    w.wait(ANSWER);
    refused(w.rules.try_release_unanswered(&case), Error::AnswerNotLate);
    assert!(!w.can_send());
}

#[test]
fn a_court_order_does_not_wait_for_the_reviewer() {
    let w = world();
    let case = w.freeze_with_order(true);
    w.appeal(case);
    w.wait(ANSWER);
    refused(w.rules.try_release_unanswered(&case), Error::AnswerNotLate);
    w.answer(case, true); // late, and still recorded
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

#[test]
fn the_reviewer_cannot_uphold_a_freeze_before_there_is_an_order() {
    let w = world();
    let case = w.freeze();
    w.appeal(case);
    refused(
        w.rules.try_decide(&case, &true, &hash(&w.env, 4)),
        Error::NoOrder,
    );
    w.rules.confirm(&w.two, &case, &hash(&w.env, 2), &false);
    w.answer(case, true);
}

#[test]
fn the_reviewer_can_lift_a_freeze_that_has_no_order() {
    let w = world();
    let case = w.freeze();
    w.appeal(case);
    w.answer(case, false);
    assert_eq!(w.rules.case(&case).ending, Ending::AppealAccepted);
    assert!(w.can_send());
}

#[test]
fn the_reviewers_time_starts_once_there_is_an_order() {
    let w = world();
    let case = w.freeze();
    w.appeal(case);
    w.wait(ANSWER); // the reviewer's whole time, still inside the emergency window
    refused(w.rules.try_release_unanswered(&case), Error::AnswerNotLate);
    w.rules.confirm(&w.two, &case, &hash(&w.env, 2), &false);
    w.wait(ANSWER - 1);
    refused(w.rules.try_release_unanswered(&case), Error::AnswerNotLate);
    w.wait(1);
    w.rules.release_unanswered(&case);
    assert!(w.can_send());
}

#[test]
fn releasing_a_court_order_protects_nobody() {
    let w = world();
    let case = w.freeze_with_order(true);
    w.appeal(case);
    w.rules.release(&w.one, &w.two, &case);
    // Had this been any other order, the unanswered appeal would now stop one officer.
    w.freeze();
    assert!(!w.can_send());
}
