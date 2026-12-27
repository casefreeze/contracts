//! A smart wallet, for tests only. The wallet is a contract, so it is the network that asks it, through
//! `__check_auth`, whether a call made in its name was approved. It says yes to its owner's signature.
#![no_std]
use soroban_sdk::{
    auth::{Context, CustomAccountInterface},
    contract, contracterror, contractimpl, contracttype,
    crypto::Hash,
    BytesN, Env, Vec,
};

/// The same shape as the signature of an ordinary Stellar account, so that the same tools can sign.
#[contracttype]
pub struct Signature {
    pub public_key: BytesN<32>,
    pub signature: BytesN<64>,
}

#[contracttype]
enum Key {
    Owner,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotTheOwner = 1,
}

#[contract]
pub struct Wallet;

#[contractimpl]
impl Wallet {
    pub fn __constructor(e: &Env, owner: BytesN<32>) {
        e.storage().instance().set(&Key::Owner, &owner);
    }
}

#[contractimpl]
impl CustomAccountInterface for Wallet {
    type Signature = Vec<Signature>;
    type Error = Error;

    fn __check_auth(
        e: Env,
        payload: Hash<32>,
        signatures: Vec<Signature>,
        _calls: Vec<Context>,
    ) -> Result<(), Error> {
        let owner: BytesN<32> = e.storage().instance().get(&Key::Owner).unwrap();
        let signed = signatures.get(0).ok_or(Error::NotTheOwner)?;
        if signatures.len() != 1 || signed.public_key != owner {
            return Err(Error::NotTheOwner);
        }
        // Stops the call if the signature is wrong.
        e.crypto()
            .ed25519_verify(&owner, &payload.into(), &signed.signature);
        Ok(())
    }
}
