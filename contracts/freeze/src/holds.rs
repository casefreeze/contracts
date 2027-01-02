//! The issuer's hold. The issuer can stop an account with its own key for a reason of its own, and
//! the token cannot tell that stop from a case's. A hold says so, and closing the last case then
//! leaves the account stopped for as long as an emergency freeze lasts. Longer takes a case.

use soroban_sdk::{panic_with_error, Address, BytesN, Env};

use crate::cases;
use crate::types::{Error, Held, Hold, HoldEnded, HoldStarted, Key};

/// The issuer's hold on a holder, until it has ended.
pub fn get(e: &Env, holder: &Address) -> Option<Hold> {
    e.storage().persistent().get(&Key::Held(holder.clone()))
}

fn save(e: &Env, holder: &Address, hold: &Hold) {
    let key = Key::Held(holder.clone());
    e.storage().persistent().set(&key, hold);
    cases::renew(e, &key);
}

/// How many holders have a hold that has not ended.
pub fn pending(e: &Env) -> u64 {
    e.storage().instance().get(&Key::HeldAll).unwrap_or(0)
}

fn set_pending(e: &Env, count: u64) {
    e.storage().instance().set(&Key::HeldAll, &count);
}

/// Records the issuer's hold on a holder who is under a case.
pub fn record(e: &Env, holder: Address, reason: BytesN<32>) {
    // With no case open the issuer's own stop is never undone, so there is nothing to hold.
    if cases::standing(e, &holder).open == 0 {
        panic_with_error!(e, Error::NoOpenCase);
    }
    if get(e, &holder).is_none() {
        set_pending(e, pending(e) + 1);
    }
    let hold = Hold {
        reason: reason.clone(),
        until: 0,
    };
    save(e, &holder, &hold);
    Held { holder, reason }.publish(e);
}

fn end(e: &Env, holder: &Address) {
    e.storage().persistent().remove(&Key::Held(holder.clone()));
    set_pending(e, pending(e) - 1);
    HoldEnded {
        holder: holder.clone(),
    }
    .publish(e);
}

/// Called when a holder's last case closes. True when a hold keeps them stopped. The hold's time
/// starts at the first such close, and lasts `lasts` seconds.
pub fn outlasts_the_cases(e: &Env, holder: &Address, lasts: u64) -> bool {
    let Some(mut hold) = get(e, holder) else {
        return false;
    };
    let now = e.ledger().timestamp();
    if hold.until == 0 {
        hold.until = now.saturating_add(lasts);
        save(e, holder, &hold);
        HoldStarted {
            holder: holder.clone(),
            until: hold.until,
        }
        .publish(e);
        return true;
    }
    if now < hold.until {
        return true;
    }
    end(e, holder);
    false
}

/// Ends a hold whose time is over, and unfreezes the holder.
pub fn lift(e: &Env, holder: Address) {
    let Some(hold) = get(e, &holder) else {
        panic_with_error!(e, Error::NoHold);
    };
    if cases::standing(e, &holder).open > 0 {
        panic_with_error!(e, Error::CasesOpen);
    }
    if e.ledger().timestamp() < hold.until {
        panic_with_error!(e, Error::NotExpired);
    }
    end(e, &holder);
    cases::unfreeze(e, &cases::config(e).token, &holder);
}
