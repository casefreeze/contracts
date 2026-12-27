//! Shared setup for the tests.

mod appeals;
mod contracts;
mod handback;
mod limits;
mod records;
mod refreeze;
mod rotate;
mod rules;
mod signatures;
mod take;
mod wallets;

use super::*;
use soroban_sdk::{
    testutils::{Address as _, IssuerFlags, Ledger},
    token::{StellarAssetClient, TokenClient},
    vec,
};

pub const WINDOW: u64 = 1000;
pub const COOLDOWN: u64 = 5000;
pub const NOTICE: u64 = 300;
pub const ANSWER: u64 = 700;

pub struct World {
    pub env: Env,
    pub rules: CaseFreezeClient<'static>,
    pub token: TokenClient<'static>,
    pub admin: StellarAssetClient<'static>,
    pub one: Address,
    pub two: Address,
    pub reviewer: Address,
    pub holder: Address,
    pub other: Address,
}

pub fn hash(env: &Env, n: u8) -> BytesN<32> {
    BytesN::from_array(env, &[n; 32])
}

pub fn world() -> World {
    let env = Env::default();
    env.mock_all_auths();
    let issuer = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(issuer);
    sac.issuer().set_flag(IssuerFlags::RevocableFlag);
    sac.issuer().set_flag(IssuerFlags::ClawbackEnabledFlag);
    let token = sac.address();
    let (one, two, reviewer) = (
        Address::generate(&env),
        Address::generate(&env),
        Address::generate(&env),
    );
    let officers = vec![&env, one.clone(), two.clone()];
    let id = env.register(
        CaseFreeze,
        (
            token.clone(),
            officers,
            reviewer.clone(),
            WINDOW,
            COOLDOWN,
            NOTICE,
            ANSWER,
        ),
    );
    let admin = StellarAssetClient::new(&env, &token);
    let holder = Address::generate(&env);
    let other = Address::generate(&env);
    admin.mint(&holder, &100);
    admin.set_admin(&id);
    World {
        rules: CaseFreezeClient::new(&env, &id),
        token: TokenClient::new(&env, &token),
        admin,
        env,
        one,
        two,
        reviewer,
        holder,
        other,
    }
}

impl World {
    pub fn can_send(&self) -> bool {
        self.token
            .try_transfer(&self.holder, &self.other, &1)
            .is_ok()
    }
    pub fn wait(&self, seconds: u64) {
        self.env.ledger().with_mut(|l| l.timestamp += seconds);
    }
    /// One officer freezes the holder.
    pub fn freeze(&self) -> u64 {
        self.rules
            .freeze(&self.one, &self.holder, &hash(&self.env, 1))
    }
    /// Two officers freeze the holder with an order.
    pub fn freeze_with_order(&self, court: bool) -> u64 {
        self.rules.freeze_with_order(
            &self.one,
            &self.two,
            &self.holder,
            &hash(&self.env, 1),
            &hash(&self.env, 2),
            &court,
        )
    }
}

pub fn refused<T: core::fmt::Debug, E: core::fmt::Debug>(
    result: Result<T, Result<soroban_sdk::Error, E>>,
    why: Error,
) {
    assert_eq!(result.unwrap_err().unwrap(), why.into());
}
