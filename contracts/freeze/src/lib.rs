//! Case rules for freezing a Stellar asset. Testnet only, not audited.
//!
//! This contract is made the administrator of a Stellar asset contract, so a freeze goes through
//! a case: who was frozen, why, an appeal, and how it ended.
//!
//! * One officer can freeze at once. Anyone can lift that freeze after `emergency_window` seconds
//!   unless a second officer attaches an order first. Nothing runs on a timer: somebody has to call
//!   `release_expired`.
//! * One officer cannot freeze the same holder again until `cooldown` seconds after that window.
//!   Two officers with an order always can.
//! * The holder can appeal once per case. A reviewer who rejects the freeze releases it, except on
//!   a court order, which only two officers can release.
//! * The reviewer can uphold a freeze only once it has an order.
//! * The reviewer has `answer_time` seconds from when there is both an appeal and an order. After
//!   that anyone can release the holder with `release_unanswered`, except on a court order.
//! * When the reviewer accepts an appeal, or a freeze with an order ends while the appeal has no
//!   answer, only a court order can freeze that holder again until `cooldown` seconds have passed.
//! * A holder has at most one open case that is not from a court, and stays frozen while any of
//!   their cases is open.
//! * A holder who re-creates an empty trustline is allowed again. An officer can `refreeze`.
//! * The admin role goes back only when two officers and the reviewer sign and no case is open.
//! * Officers are replaced only when two of them, the reviewer and everyone who joins sign.
//! * Each change keeps a case stored for 90 days. Anyone can renew it with `keep_alive`.
//! * Two officers can take tokens back only on a case with an order, only after the notice period,
//!   and not while an appeal is unanswered unless the order is from a court.
//!
//! Only fingerprints (hashes) of reasons, orders and appeals are stored, never their text.
#![no_std]
// The constructor takes the whole setup at once, so that a contract is never half configured. The allow has to
// cover the crate, because the contract macros copy the list of arguments.
#![allow(clippy::too_many_arguments)]

mod cases;
mod types;

pub use types::{Case, Config, Ending, Error};

use soroban_sdk::{
    contract, contractimpl, panic_with_error, token::StellarAssetClient, Address, BytesN, Env, Vec,
};
use types::{Appealed, Confirmed, Decided, HandedBack, Key, OfficersChanged, Refrozen, Taken};

#[contract]
pub struct CaseFreeze;

#[contractimpl]
impl CaseFreeze {
    pub fn __constructor(
        e: &Env,
        token: Address,
        officers: Vec<Address>,
        reviewer: Address,
        emergency_window: u64,
        cooldown: u64,
        notice: u64,
        answer_time: u64,
    ) {
        cases::check_people(e, &officers, &reviewer);
        if emergency_window == 0 || cooldown == 0 || notice == 0 || answer_time == 0 {
            panic_with_error!(e, Error::BadSetup);
        }
        let config = Config {
            token,
            officers,
            reviewer,
            emergency_window,
            cooldown,
            notice,
            answer_time,
        };
        e.storage().instance().set(&Key::Config, &config);
    }

    /// One officer freezes `holder` now. Returns the case number.
    pub fn freeze(e: &Env, officer: Address, holder: Address, reason: BytesN<32>) -> u64 {
        let config = cases::officer(e, &officer);
        let now = e.ledger().timestamp();
        let blocked = Key::BlockedUntil(holder.clone());
        if now < e.storage().persistent().get(&blocked).unwrap_or(0) {
            panic_with_error!(e, Error::TooSoon);
        }
        let expires_at = now + config.emergency_window;
        e.storage()
            .persistent()
            .set(&blocked, &(expires_at + config.cooldown));
        e.storage()
            .persistent()
            .extend_ttl(&blocked, cases::KEEP_FOR, cases::KEEP_FOR);
        cases::open(
            e,
            &config.token,
            Case {
                holder,
                opened_by: officer,
                reason,
                order: None,
                court: false,
                ordered_at: 0,
                taken: 0,
                expires_at,
                appeal: None,
                decision: None,
                ending: Ending::Open,
                opened_at: e.ledger().timestamp(),
                appealed_at: 0,
                closed_at: 0,
            },
        )
    }

    /// Two officers freeze `holder` with an order already in hand. This freeze does not expire.
    /// `court` marks an order from a court or agency, which the reviewer cannot overturn.
    pub fn freeze_with_order(
        e: &Env,
        officer: Address,
        second: Address,
        holder: Address,
        reason: BytesN<32>,
        order: BytesN<32>,
        court: bool,
    ) -> u64 {
        let config = cases::two_officers(e, &officer, &second);
        let case_id = cases::open(
            e,
            &config.token,
            Case {
                holder,
                opened_by: officer,
                reason,
                order: Some(order.clone()),
                court,
                ordered_at: e.ledger().timestamp(),
                taken: 0,
                expires_at: 0,
                appeal: None,
                decision: None,
                ending: Ending::Open,
                opened_at: e.ledger().timestamp(),
                appealed_at: 0,
                closed_at: 0,
            },
        );
        Confirmed {
            case_id,
            order,
            court,
        }
        .publish(e);
        case_id
    }

    /// A second officer attaches the order, before the emergency window ends.
    pub fn confirm(e: &Env, officer: Address, case_id: u64, order: BytesN<32>, court: bool) {
        cases::officer(e, &officer);
        let mut case = cases::get_open(e, case_id);
        if officer == case.opened_by {
            panic_with_error!(e, Error::SecondOfficerNeeded);
        }
        if case.order.is_some() {
            panic_with_error!(e, Error::AlreadyConfirmed);
        }
        if cases::lapsed(e, &case) {
            panic_with_error!(e, Error::Expired);
        }
        if court {
            let mut standing = cases::standing(e, &case.holder);
            standing.ordinary = None;
            cases::set_standing(e, &case.holder, &standing);
        }
        case.order = Some(order.clone());
        case.court = court;
        case.ordered_at = e.ledger().timestamp();
        case.expires_at = 0;
        cases::save(e, case_id, &case);
        Confirmed {
            case_id,
            order,
            court,
        }
        .publish(e);
    }

    /// Anyone can lift an emergency freeze that nobody confirmed in time.
    pub fn release_expired(e: &Env, case_id: u64) {
        let case = cases::get_open(e, case_id);
        if !cases::lapsed(e, &case) {
            panic_with_error!(e, Error::NotExpired);
        }
        cases::close(e, case_id, case, Ending::Expired);
    }

    /// Anyone can release a holder whose appeal the reviewer did not answer in time.
    pub fn release_unanswered(e: &Env, case_id: u64) {
        let case = cases::get_open(e, case_id);
        if !cases::answer_late(e, &case) {
            panic_with_error!(e, Error::AnswerNotLate);
        }
        cases::close(e, case_id, case, Ending::Unanswered);
    }

    /// One officer can withdraw a freeze that has no order yet.
    pub fn withdraw(e: &Env, officer: Address, case_id: u64) {
        cases::officer(e, &officer);
        let case = cases::get_open(e, case_id);
        if case.order.is_some() {
            panic_with_error!(e, Error::SecondOfficerNeeded);
        }
        cases::close(e, case_id, case, Ending::Withdrawn);
    }

    /// Two officers release any open case.
    pub fn release(e: &Env, officer: Address, second: Address, case_id: u64) {
        cases::two_officers(e, &officer, &second);
        let case = cases::get_open(e, case_id);
        cases::close(e, case_id, case, Ending::Released);
    }

    /// Two officers take tokens back under an ordered case. The case stays open.
    pub fn clawback(e: &Env, officer: Address, second: Address, case_id: u64, amount: i128) {
        let config = cases::two_officers(e, &officer, &second);
        let mut case = cases::get_open(e, case_id);
        if case.order.is_none() {
            panic_with_error!(e, Error::NoOrder);
        }
        if e.ledger().timestamp() < case.ordered_at + config.notice {
            panic_with_error!(e, Error::NoticeRunning);
        }
        if !case.court && case.appeal.is_some() && case.decision.is_none() {
            panic_with_error!(e, Error::AppealPending);
        }
        if amount <= 0 {
            panic_with_error!(e, Error::BadAmount);
        }
        let token = StellarAssetClient::new(e, &config.token);
        if token.try_clawback(&case.holder, &amount).is_err() {
            panic_with_error!(e, Error::TokenRefused);
        }
        case.taken += amount;
        cases::save(e, case_id, &case);
        Taken {
            holder: case.holder,
            case_id,
            amount,
        }
        .publish(e);
    }

    /// One officer applies an open case's freeze again, for example after the holder deleted the
    /// trustline and added it back.
    pub fn refreeze(e: &Env, officer: Address, case_id: u64) {
        let config = cases::officer(e, &officer);
        let case = cases::get_open(e, case_id);
        if cases::lapsed(e, &case) || cases::answer_late(e, &case) {
            panic_with_error!(e, Error::Expired);
        }
        StellarAssetClient::new(e, &config.token).set_authorized(&case.holder, &false);
        Refrozen {
            holder: case.holder,
            case_id,
        }
        .publish(e);
    }

    /// Gives the token's admin role to `new_admin`, which ends this contract's power over it.
    pub fn hand_back(e: &Env, officer: Address, second: Address, new_admin: Address) {
        let config = cases::two_officers(e, &officer, &second);
        config.reviewer.require_auth();
        if cases::all_open(e) > 0 {
            panic_with_error!(e, Error::CasesOpen);
        }
        StellarAssetClient::new(e, &config.token).set_admin(&new_admin);
        HandedBack { new_admin }.publish(e);
    }

    /// Replaces the list of officers, for example when one leaves or loses a key. Open cases carry
    /// on under the new list. Everyone who joins signs too, which proves that their key works.
    pub fn rotate_officers(e: &Env, officer: Address, second: Address, officers: Vec<Address>) {
        let mut config = cases::two_officers(e, &officer, &second);
        config.reviewer.require_auth();
        cases::check_people(e, &officers, &config.reviewer);
        for joining in officers.iter().filter(|o| !config.officers.contains(o)) {
            joining.require_auth();
        }
        config.officers = officers.clone();
        e.storage().instance().set(&Key::Config, &config);
        OfficersChanged { officers }.publish(e);
    }

    pub fn appeal(e: &Env, case_id: u64, appeal: BytesN<32>) {
        let mut case = cases::get_open(e, case_id);
        case.holder.require_auth();
        if case.appeal.is_some() {
            panic_with_error!(e, Error::AlreadyAppealed);
        }
        case.appeal = Some(appeal.clone());
        case.appealed_at = e.ledger().timestamp();
        cases::save(e, case_id, &case);
        Appealed { case_id, appeal }.publish(e);
    }

    /// The reviewer answers an appeal. `upheld` means the freeze was right, which the reviewer can
    /// say only once there is an order to judge, and only in time.
    pub fn decide(e: &Env, case_id: u64, upheld: bool, decision: BytesN<32>) {
        cases::config(e).reviewer.require_auth();
        let mut case = cases::get_open(e, case_id);
        if case.appeal.is_none() {
            panic_with_error!(e, Error::NoAppeal);
        }
        if case.decision.is_some() {
            panic_with_error!(e, Error::AlreadyDecided);
        }
        if upheld && case.order.is_none() {
            panic_with_error!(e, Error::NoOrder);
        }
        if upheld && cases::answer_late(e, &case) {
            panic_with_error!(e, Error::AnswerTooLate);
        }
        case.decision = Some(decision.clone());
        cases::save(e, case_id, &case);
        Decided {
            case_id,
            upheld,
            decision,
        }
        .publish(e);
        // A court order stands even when the reviewer disagrees; the disagreement stays on record.
        if !upheld && !case.court {
            cases::close(e, case_id, case, Ending::AppealAccepted);
        }
    }

    /// Who may act, on which token, and the time limits. Only the officers can change later.
    pub fn config(e: &Env) -> Config {
        cases::config(e)
    }

    pub fn case(e: &Env, case_id: u64) -> Case {
        cases::get(e, case_id)
    }

    /// How many cases have ever been opened, numbered from 1.
    pub fn case_count(e: &Env) -> u64 {
        cases::total(e)
    }

    /// Anyone can renew a case's storage.
    pub fn keep_alive(e: &Env, case_id: u64) {
        cases::keep(e, case_id);
    }

    pub fn open_cases(e: &Env, holder: Address) -> u32 {
        cases::standing(e, &holder).open
    }

    /// True when a case says the holder is frozen but the token says they are not: somebody
    /// went around this contract, for example with the issuer's own key.
    pub fn bypassed(e: &Env, holder: Address) -> bool {
        let config = cases::config(e);
        let token = StellarAssetClient::new(e, &config.token);
        // An error here means there is no trustline, so the holder cannot use the token.
        cases::standing(e, &holder).open > 0
            && matches!(token.try_authorized(&holder), Ok(Ok(true)))
    }
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod test;
