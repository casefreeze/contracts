//! What the contract announces. Anyone watching the network learns of each step from these.

use super::*;
use crate::types::{
    Appealed, CaseClosed, Confirmed, Decided, Frozen, HandedBack, Held, HoldEnded, HoldStarted,
    Refrozen,
};
use soroban_sdk::{testutils::Events as _, Event as _};

/// The last call announced exactly these, in this order. Call it before any other call.
macro_rules! announced {
    ($w:expr, $($event:expr),+) => {
        assert_eq!(
            $w.env.events().all().filter_by_contract(&$w.rules.address),
            std::vec![$($event.to_xdr(&$w.env, &$w.rules.address)),+]
        )
    };
}

#[test]
fn a_hold_is_announced_from_start_to_end() {
    let w = world();
    let holder = w.holder.clone();
    let case = w.freeze_with_order(false);
    w.rules.appeal(&case, &hash(&w.env, 3));

    let reason = hash(&w.env, 5);
    w.rules.hold(&w.issuer, &holder, &reason);
    announced!(
        w,
        Held {
            holder: holder.clone(),
            reason
        }
    );
    // The appeal is accepted, and the issuer's hold still stands.
    let decision = hash(&w.env, 4);
    w.rules.decide(&case, &false, &decision);
    announced!(
        w,
        Decided {
            case_id: 1,
            upheld: false,
            decision
        },
        HoldStarted {
            holder: holder.clone(),
            until: WINDOW
        },
        CaseClosed {
            holder: holder.clone(),
            case_id: 1,
            unfrozen: false
        }
    );
    w.wait(WINDOW);
    w.rules.release_held(&holder);
    announced!(w, HoldEnded { holder });
}

#[test]
fn each_step_is_announced() {
    let w = world();
    let holder = w.holder.clone();
    let frozen = |case_id, expires_at| Frozen {
        holder: holder.clone(),
        case_id,
        reason: hash(&w.env, 1),
        expires_at,
    };
    let closed = |case_id, unfrozen| CaseClosed {
        holder: holder.clone(),
        case_id,
        unfrozen,
    };
    let confirmed = |case_id, court| Confirmed {
        case_id,
        order: hash(&w.env, 2),
        court,
    };

    let first = w.freeze();
    announced!(w, frozen(1, WINDOW));

    let appeal = hash(&w.env, 3);
    w.rules.appeal(&first, &appeal);
    announced!(w, Appealed { case_id: 1, appeal });

    w.rules.confirm(&w.two, &first, &hash(&w.env, 2), &false);
    announced!(w, confirmed(1, false));

    w.rules.refreeze(&w.one, &first);
    announced!(
        w,
        Refrozen {
            holder: holder.clone(),
            case_id: 1
        }
    );

    let second = w.freeze_with_order(true);
    announced!(w, frozen(2, 0), confirmed(2, true));

    // The court's case still holds, and the announcement says so.
    let decision = hash(&w.env, 4);
    w.rules.decide(&first, &false, &decision);
    announced!(
        w,
        Decided {
            case_id: 1,
            upheld: false,
            decision
        },
        closed(1, false)
    );

    w.rules.release(&w.one, &w.two, &second);
    announced!(w, closed(2, true));

    let new_admin = w.issuer.clone();
    w.rules.hand_back(&w.one, &w.two, &new_admin);
    announced!(w, HandedBack { new_admin });
}
