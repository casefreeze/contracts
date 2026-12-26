//! A contract that holds tokens, for tests only. Anyone can call it.
#![no_std]
use soroban_sdk::{
    contract, contractclient, contractimpl, token::TokenClient, Address, BytesN, Env,
};

#[contractclient(name = "RulesClient")]
pub trait Rules {
    fn appeal(env: Env, case_id: u64, appeal: BytesN<32>);
}

#[contract]
pub struct Holder;

#[contractimpl]
impl Holder {
    /// Pays `amount` of `token` out of this contract.
    pub fn send(e: &Env, token: Address, to: Address, amount: i128) {
        TokenClient::new(e, &token).transfer(&e.current_contract_address(), &to, &amount);
    }

    /// Appeals a case about this contract. A contract that cannot make this call cannot appeal.
    pub fn appeal_to(e: &Env, rules: Address, case_id: u64, appeal: BytesN<32>) {
        RulesClient::new(e, &rules).appeal(&case_id, &appeal);
    }
}
