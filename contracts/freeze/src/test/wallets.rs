//! A holder with a smart wallet: a contract that checks its owner's signature itself, as a passkey
//! wallet does. The rules contract does nothing special for it. These tests sign for real, so the
//! wallet's own check runs instead of the test approving everything.

use super::*;
use ed25519_dalek::{Signer, SigningKey};
use soroban_sdk::{
    xdr::{
        HashIdPreimage, HashIdPreimageSorobanAuthorization, InvokeContractArgs, Limits, ScAddress,
        ScVal, SorobanAddressCredentials, SorobanAuthorizationEntry, SorobanAuthorizedFunction,
        SorobanAuthorizedInvocation, SorobanCredentials, VecM, WriteXdr,
    },
    Bytes, IntoVal, TryFromVal, Val, Vec,
};
use test_wallet::{Signature, Wallet};

const OWNER: u8 = 7;
const STRANGER: u8 = 8;

fn key(n: u8) -> SigningKey {
    SigningKey::from_bytes(&[n; 32])
}

/// The world with a smart wallet as the holder, with 100 tokens.
fn held() -> World {
    let mut w = world();
    let owner = BytesN::from_array(&w.env, &key(OWNER).verifying_key().to_bytes());
    w.holder = w.env.register(Wallet, (owner,));
    w.admin.mint(&w.holder, &100);
    w
}

/// Approves one call in the wallet's name, signed by `signer`. Nothing else is approved after this.
/// `nonce` must differ between approvals that are used.
fn sign(w: &World, signer: u8, nonce: i64, contract: &Address, function: &str, args: Vec<Val>) {
    let env = &w.env;
    let args: std::vec::Vec<ScVal> = args
        .iter()
        .map(|a| ScVal::try_from_val(env, &a).unwrap())
        .collect();
    let call = SorobanAuthorizedInvocation {
        function: SorobanAuthorizedFunction::ContractFn(InvokeContractArgs {
            contract_address: ScAddress::from(contract),
            function_name: function.try_into().unwrap(),
            args: args.try_into().unwrap(),
        }),
        sub_invocations: VecM::default(),
    };
    let expires = env.ledger().sequence() + 100;
    let preimage = HashIdPreimage::SorobanAuthorization(HashIdPreimageSorobanAuthorization {
        network_id: soroban_sdk::xdr::Hash(env.ledger().network_id().to_array()),
        nonce,
        signature_expiration_ledger: expires,
        invocation: call.clone(),
    });
    let raw = preimage.to_xdr(Limits::none()).unwrap();
    let payload = env
        .crypto()
        .sha256(&Bytes::from_slice(env, &raw))
        .to_array();
    let key = key(signer);
    let signature = soroban_sdk::vec![
        env,
        Signature {
            public_key: BytesN::from_array(env, &key.verifying_key().to_bytes()),
            signature: BytesN::from_array(env, &key.sign(&payload).to_bytes()),
        }
    ];
    let signature: Val = signature.into_val(env);
    env.set_auths(&[SorobanAuthorizationEntry {
        credentials: SorobanCredentials::Address(SorobanAddressCredentials {
            address: ScAddress::from(&w.holder),
            nonce,
            signature_expiration_ledger: expires,
            signature: ScVal::try_from_val(env, &signature).unwrap(),
        }),
        root_invocation: call,
    }]);
}

#[test]
fn a_smart_wallets_owner_can_appeal_and_send_again_after_winning() {
    let w = held();
    let case = w.freeze_with_order(false);
    let appeal = hash(&w.env, 3);
    let args: Vec<Val> = (case, appeal.clone()).into_val(&w.env);

    sign(&w, STRANGER, 1, &w.rules.address, "appeal", args.clone());
    assert!(w.rules.try_appeal(&case, &appeal).is_err());
    assert_eq!(w.rules.case(&case).appeal, None);

    // The freeze is on the tokens: the owner can still sign for the wallet.
    sign(&w, OWNER, 1, &w.rules.address, "appeal", args);
    w.rules.appeal(&case, &appeal);
    assert_eq!(w.rules.case(&case).appeal, Some(appeal));

    w.env.mock_all_auths();
    w.rules.decide(&case, &false, &hash(&w.env, 4));
    let send: Vec<Val> = (w.holder.clone(), w.other.clone(), 1i128).into_val(&w.env);
    sign(&w, OWNER, 2, &w.token.address, "transfer", send);
    w.token.transfer(&w.holder, &w.other, &1);
    assert_eq!(w.token.balance(&w.holder), 99);
}

#[test]
fn a_frozen_smart_wallet_cannot_send_even_with_its_owners_signature() {
    let w = held();
    w.freeze_with_order(false);
    let send: Vec<Val> = (w.holder.clone(), w.other.clone(), 1i128).into_val(&w.env);
    sign(&w, OWNER, 1, &w.token.address, "transfer", send);
    assert!(w.token.try_transfer(&w.holder, &w.other, &1).is_err());
    assert_eq!(w.token.balance(&w.holder), 100);
}
