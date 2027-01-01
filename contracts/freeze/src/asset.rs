//! What the token says about the asset it is the contract of.

use soroban_sdk::{token::TokenClient, Address, Env};

/// True when `who` is the account that issued the asset. The contract of a classic asset is named
/// "CODE:ISSUER", so the name ends in the issuer's address.
pub fn issued_by(e: &Env, token: &Address, who: &Address) -> bool {
    let name = TokenClient::new(e, token).name().to_bytes();
    let who = who.to_string().to_bytes();
    name.len() > who.len() && name.slice(name.len() - who.len()..) == who
}
