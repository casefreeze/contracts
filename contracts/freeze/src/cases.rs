//! Who may act, and how a case is stored, opened and closed.

use soroban_sdk::{panic_with_error, token::StellarAssetClient, Address, Env, Vec};

use crate::types::{Case, CaseClosed, Config, Ending, Error, Frozen, Key};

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
fn renew(e: &Env, key: &Key) {
    e.storage()
        .persistent()
        .extend_ttl(key, RENEW_BELOW, KEEP_FOR);
    e.storage().instance().extend_ttl(RENEW_BELOW, KEEP_FOR);
}

/// Renews everything a case relies on.
pub fn keep(e: &Env, case_id: u64) {
    let case = get(e, case_id);
    renew(e, &Key::Case(case_id));
    renew(e, &Key::Open(case.holder));
}

pub fn save(e: &Env, case_id: u64, case: &Case) {
    e.storage().persistent().set(&Key::Case(case_id), case);
    renew(e, &Key::Case(case_id));
}

fn set_open_count(e: &Env, holder: &Address, count: u32) {
    let key = Key::Open(holder.clone());
    e.storage().persistent().set(&key, &count);
    renew(e, &key);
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

pub fn open_count(e: &Env, holder: &Address) -> u32 {
    e.storage()
        .persistent()
        .get(&Key::Open(holder.clone()))
        .unwrap_or(0)
}

/// Freezes the holder named in `case` and records it. Returns the case number.
pub fn open(e: &Env, token: &Address, case: Case) -> u64 {
    let token = StellarAssetClient::new(e, token);
    let open = open_count(e, &case.holder);
    if open == 0 && !token.authorized(&case.holder) {
        panic_with_error!(e, Error::AlreadyFrozenOutside);
    }
    token.set_authorized(&case.holder, &false);

    let case_id = total(e) + 1;
    e.storage().instance().set(&Key::Next, &(case_id + 1));
    save(e, case_id, &case);
    set_open_count(e, &case.holder, open + 1);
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

/// Closes a case, and unfreezes the holder when it was their last open one.
pub fn close(e: &Env, case_id: u64, mut case: Case, ending: Ending) {
    case.ending = ending;
    case.closed_at = e.ledger().timestamp();
    save(e, case_id, &case);
    let left = open_count(e, &case.holder) - 1;
    set_open_count(e, &case.holder, left);
    set_all_open(e, all_open(e) - 1);
    if left == 0 {
        let token = StellarAssetClient::new(e, &config(e).token);
        // A holder can delete an empty trustline while frozen. Then there is nothing to unfreeze,
        // and failing here would leave the case open for good.
        if token.try_authorized(&case.holder).is_ok() {
            token.set_authorized(&case.holder, &true);
        }
    }
    CaseClosed {
        holder: case.holder,
        case_id,
        unfrozen: left == 0,
    }
    .publish(e);
}
