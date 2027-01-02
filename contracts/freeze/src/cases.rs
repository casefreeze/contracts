//! Who may act, and how a case is stored, opened and closed.

use soroban_sdk::{panic_with_error, token::StellarAssetClient, Address, Env, Vec};

use crate::holds;
use crate::types::{Case, CaseClosed, Config, Ending, Error, Frozen, Key, Standing};

const DAY: u32 = 17_280; // ledgers, at about five seconds each
/// How long a stored entry lasts from the change that renewed it.
pub const KEEP_FOR: u32 = 90 * DAY;
/// Entries are renewed only once less than this is left, so not every change pays rent.
const RENEW_BELOW: u32 = 60 * DAY;

pub fn config(e: &Env) -> Config {
    e.storage().instance().get(&Key::Config).unwrap()
}

/// Checks that every rule needing two different people can be met: at least two officers, nobody
/// listed twice, and a reviewer who is not one of them.
pub fn check_people(e: &Env, officers: &Vec<Address>, reviewer: &Address) {
    let repeated = officers
        .iter()
        .enumerate()
        .any(|(i, o)| officers.first_index_of(&o) != Some(i as u32));
    if officers.len() < 2 || repeated || officers.contains(reviewer) {
        panic_with_error!(e, Error::BadSetup);
    }
}

/// Checks that `who` is an officer and signed this call.
pub fn officer(e: &Env, who: &Address) -> Config {
    let config = config(e);
    if !config.officers.contains(who) {
        panic_with_error!(e, Error::NotAnOfficer);
    }
    who.require_auth();
    config
}

pub fn two_officers(e: &Env, first: &Address, second: &Address) -> Config {
    if first == second {
        panic_with_error!(e, Error::SecondOfficerNeeded);
    }
    officer(e, first);
    officer(e, second)
}

pub fn get(e: &Env, case_id: u64) -> Case {
    e.storage()
        .persistent()
        .get(&Key::Case(case_id))
        .unwrap_or_else(|| panic_with_error!(e, Error::NoSuchCase))
}

pub fn get_open(e: &Env, case_id: u64) -> Case {
    let case = get(e, case_id);
    if case.ending != Ending::Open {
        panic_with_error!(e, Error::CaseClosed);
    }
    case
}

/// Keeps one entry, and the contract itself, from being archived.
pub fn renew(e: &Env, key: &Key) {
    e.storage()
        .persistent()
        .extend_ttl(key, RENEW_BELOW, KEEP_FOR);
    e.storage().instance().extend_ttl(RENEW_BELOW, KEEP_FOR);
}

/// Renews everything a case relies on.
pub fn keep(e: &Env, case_id: u64) {
    let case = get(e, case_id);
    renew(e, &Key::Case(case_id));
    if holds::get(e, &case.holder).is_some() {
        renew(e, &Key::Held(case.holder.clone()));
    }
    renew(e, &Key::Standing(case.holder));
}

pub fn save(e: &Env, case_id: u64, case: &Case) {
    e.storage().persistent().set(&Key::Case(case_id), case);
    renew(e, &Key::Case(case_id));
}

pub fn standing(e: &Env, holder: &Address) -> Standing {
    e.storage()
        .persistent()
        .get(&Key::Standing(holder.clone()))
        .unwrap_or(Standing {
            open: 0,
            ordinary: None,
            cleared_until: 0,
        })
}

pub fn set_standing(e: &Env, holder: &Address, standing: &Standing) {
    let key = Key::Standing(holder.clone());
    e.storage().persistent().set(&key, standing);
    renew(e, &key);
}

/// True once an emergency freeze has gone too long without an order.
pub fn lapsed(e: &Env, case: &Case) -> bool {
    case.order.is_none() && e.ledger().timestamp() >= case.expires_at
}

/// True once the reviewer has had their time and the appeal has no answer. Their time starts when
/// there is both an appeal and an order. A freeze without an order lifts by itself and a court order
/// does not wait for the reviewer, so neither is ever late.
pub fn answer_late(e: &Env, case: &Case) -> bool {
    if case.order.is_none() || case.court {
        return false;
    }
    let asked = case.appealed_at.max(case.ordered_at);
    let due = asked.saturating_add(config(e).answer_time);
    case.appeal.is_some() && case.decision.is_none() && e.ledger().timestamp() >= due
}

/// True when a case ends in a way that protects the holder for a while: the reviewer accepted
/// their appeal, or a freeze with an order ended while their appeal had no answer, so that officers
/// cannot release it and start again. A freeze without an order is one officer's act, and cannot
/// protect anybody without the reviewer.
fn clears_the_holder(case: &Case) -> bool {
    let unanswered = case.appeal.is_some() && case.decision.is_none() && case.order.is_some();
    !case.court && (case.ending == Ending::AppealAccepted || unanswered)
}

/// Checks that a case without a court order may be opened now. One that ran out for lack of an
/// order does not stand in the way: it is closed here.
fn allow_ordinary(e: &Env, holder: &Address) {
    if let Some(id) = standing(e, holder).ordinary {
        let earlier = get(e, id);
        if !lapsed(e, &earlier) {
            panic_with_error!(e, Error::AlreadyOpen);
        }
        close(e, id, earlier, Ending::Expired);
    }
    if e.ledger().timestamp() < standing(e, holder).cleared_until {
        panic_with_error!(e, Error::Cleared);
    }
}

pub fn all_open(e: &Env) -> u64 {
    e.storage().instance().get(&Key::OpenAll).unwrap_or(0)
}

fn set_all_open(e: &Env, count: u64) {
    e.storage().instance().set(&Key::OpenAll, &count);
}

/// How many cases have ever been opened. They are numbered from 1.
pub fn total(e: &Env) -> u64 {
    e.storage().instance().get(&Key::Next).unwrap_or(1) - 1
}

/// Freezes the holder named in `case` and records it. Returns the case number.
pub fn open(e: &Env, token: &Address, case: Case) -> u64 {
    if !case.court {
        allow_ordinary(e, &case.holder);
    }
    let token = StellarAssetClient::new(e, token);
    let mut standing = standing(e, &case.holder);
    // A holder under a hold was stopped by a case of this contract, so a new case may take them.
    if standing.open == 0
        && holds::get(e, &case.holder).is_none()
        && !token.authorized(&case.holder)
    {
        panic_with_error!(e, Error::AlreadyFrozenOutside);
    }
    token.set_authorized(&case.holder, &false);

    let case_id = total(e) + 1;
    e.storage().instance().set(&Key::Next, &(case_id + 1));
    save(e, case_id, &case);
    standing.open += 1;
    if !case.court {
        standing.ordinary = Some(case_id);
    }
    set_standing(e, &case.holder, &standing);
    set_all_open(e, all_open(e) + 1);
    Frozen {
        holder: case.holder,
        case_id,
        reason: case.reason,
        expires_at: case.expires_at,
    }
    .publish(e);
    case_id
}

/// Lets the holder use the token again.
pub fn unfreeze(e: &Env, token: &Address, holder: &Address) {
    let token = StellarAssetClient::new(e, token);
    // A holder can delete an empty trustline while frozen. Then there is nothing to unfreeze, and
    // failing here would leave the case open for good.
    if token.try_authorized(holder).is_ok() {
        token.set_authorized(holder, &true);
    }
}

/// Closes a case, and unfreezes the holder when it was their last open one and the issuer has no
/// hold on them.
pub fn close(e: &Env, case_id: u64, mut case: Case, ending: Ending) {
    case.ending = ending;
    case.closed_at = e.ledger().timestamp();
    save(e, case_id, &case);
    let config = config(e);
    let mut standing = standing(e, &case.holder);
    standing.open -= 1;
    if !case.court {
        standing.ordinary = None;
    }
    if clears_the_holder(&case) {
        standing.cleared_until = case.closed_at.saturating_add(config.cooldown);
    }
    let last = standing.open == 0;
    set_standing(e, &case.holder, &standing);
    set_all_open(e, all_open(e) - 1);
    let unfrozen = last && !holds::outlasts_the_cases(e, &case.holder, config.emergency_window);
    if unfrozen {
        unfreeze(e, &config.token, &case.holder);
    }
    CaseClosed {
        holder: case.holder,
        case_id,
        unfrozen,
    }
    .publish(e);
}
