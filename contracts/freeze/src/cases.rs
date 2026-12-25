//! Who may act, and how a case is stored, opened and closed.

use soroban_sdk::{panic_with_error, token::StellarAssetClient, Address, Env};

use crate::types::{Case, CaseClosed, Config, Error, Frozen, Key};

pub fn config(e: &Env) -> Config {
    e.storage().instance().get(&Key::Config).unwrap()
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
    if case.closed {
        panic_with_error!(e, Error::CaseClosed);
    }
    case
}

pub fn save(e: &Env, case_id: u64, case: &Case) {
    e.storage().persistent().set(&Key::Case(case_id), case);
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

    let case_id: u64 = e.storage().instance().get(&Key::Next).unwrap_or(1);
    e.storage().instance().set(&Key::Next, &(case_id + 1));
    save(e, case_id, &case);
    e.storage()
        .persistent()
        .set(&Key::Open(case.holder.clone()), &(open + 1));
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
pub fn close(e: &Env, case_id: u64, mut case: Case) {
    case.closed = true;
    save(e, case_id, &case);
    let left = open_count(e, &case.holder) - 1;
    e.storage()
        .persistent()
        .set(&Key::Open(case.holder.clone()), &left);
    if left == 0 {
        StellarAssetClient::new(e, &config(e).token).set_authorized(&case.holder, &true);
    }
    CaseClosed {
        holder: case.holder,
        case_id,
        unfrozen: left == 0,
    }
    .publish(e);
}
