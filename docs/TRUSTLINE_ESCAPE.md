# Deleting and re-adding the trustline: test report

Run on testnet on 1 January 2027, with real deployments of the rules contract (commit `e88f8db`, wasm sha256
`771cdb6aa9ceac48c754ef6e8bfdf7a3fd27136d7d31ce7e576f9691aca476df`), the Stellar CLI 30.0.1, throwaway keys and test
tokens. Every case was followed by the issuer's full revoke, as the kit did it then.

**Changed the same day:** the kit's full revoke now also leaves 0.0000001 of the token on an empty line, which stops
the line being deleted. See [what the kit does now](#what-the-kit-does-now).

## What was asked

On 28 December a holder under an open, fully revoked case sent on 100 tokens
([transaction](https://stellar.expert/explorer/testnet/tx/b7bd5db955d6f880272f3b40610c12c6c65e0f9bcc785237b4d90986f6806778)).
Why did the freeze not hold, and does it hold when the issuer has to approve new trustlines?

## Why it did not hold

- A freeze is a setting on one **trustline**, the holder's line for the token. It is not a setting on the account.
- A holder may delete an empty trustline. The freeze is deleted with it.
- A new trustline starts approved, unless the issuer requires approval (`auth_required`).
- Tokens the holder had put in a claimable balance before the freeze were never in the line.
- Delete, add, claim and pay fit in **one transaction**. No officer can act in between, so `refreeze` is too late.

## Results

"Approves by hand" means the issuer has `auth_required` on, so a new trustline can do nothing until the issuer approves
it.

| Under a case, the holder or somebody else | Issuer approves new lines automatically | Issuer approves by hand |
|---|---|---|
| Deletes the line, adds it, claims and pays, in one transaction | **worked**: 100 tokens left ([tx](https://stellar.expert/explorer/testnet/tx/9ba601007ad93a0d7b539be654a25839c4e3a6893d2757b7db6d8cadfedc1215)) | refused: the claim is not authorized ([tx](https://stellar.expert/explorer/testnet/tx/1fd36d7189bbb3b474cd1004e0b0dfae7223010da8800547f2e2007b577359a2)) |
| The same one step at a time, also after `refreeze` | not run | refused |
| Deletes the line **before** the freeze, then takes the tokens | no case could be opened; **worked** ([tx](https://stellar.expert/explorer/testnet/tx/dd0808371cc01efd520c0560a404037f59ba3b9f61b6a22df13c3f85f8042469)) | no case could be opened; refused ([tx](https://stellar.expert/explorer/testnet/tx/8203966406c2c385c90f71b2c103d1520edf99c229873bd7088c45426e801606)) |
| Tries it with 0.0000001 of the token left on the frozen line | refused: the line cannot be deleted ([tx](https://stellar.expert/explorer/testnet/tx/2d0711dd007f371b2c068b1eb3ed130ccad5bb01d72939c99518fa2f12f2fb06)) | not run |
| A second claimant takes the claimable balance | not run | **worked** ([tx](https://stellar.expert/explorer/testnet/tx/93516b7ab0e972e890a1c210696124e7afa1bbfe127b314aa3b8da7b0b41d204)) |
| The issuer approves the new line with its own key | (already approved) | **worked**: the holder claimed and paid ([tx](https://stellar.expert/explorer/testnet/tx/7c2b97a27b719d31c320e5cfccac5d9c1f815c23af6d5bebe33e7b183f5c8cda)) |

After the first row's escape, and after the issuer's approval in the last row, the contract's `bypassed` answered true.
It says the holder can send again. It does not say that tokens left.

## What this means

**Approval by hand closes the holder's own route, and it is not a fix for everything.**

- The contract does not require it, check it or know it. It is a setting on the issuer's account.
- Whoever approves new trustlines must first check that the holder has no open case. Nothing makes them.
- A claimable balance with a second claimant is out of reach of a freeze on the holder.
- A holder who deletes the line before any freeze gets no case, so no record of one and no appeal. They cannot use
  the tokens unless the line is approved.

**The 0.0000001 left on the line.** In the run above the issuer sent it by hand: approve, pay and revoke in one
transaction
([tx](https://stellar.expert/explorer/testnet/tx/7e255cb1063b480b635bc1dd6980565a31e3778275b7a701a81751b3c1d465b2)).
After release the holder claimed the parked tokens normally, and kept the extra 0.0000001.

## What the kit does now

**Why not inside the rules contract.** The contract could mint the 0.0000001 as the token's admin, but the holder can
stop it: they set a small limit on their line and fill it with an offer to buy. Tried on testnet with the issuer as the
admin: a mint through the asset contract was then refused (`Error(Contract, #10)`). A freeze does not remove offers.
This was one run by hand with the CLI, not part of a script here.

**So the kit does it**, in the transaction the issuer's key already sends: revoke, which removes the offers, then
allow, pay 0.0000001 and revoke again. The contract is unchanged and still creates no tokens.

On testnet on 1 January 2027, with a holder who had parked their tokens and filled their line with an offer to buy,
`casefreeze freeze` left 0.0000001 on the line and the network refused both the delete and the one-transaction escape:
[`scripts/testnet-empty-line.sh`](https://github.com/casefreeze/kit/blob/main/scripts/testnet-empty-line.sh) in the kit.
The released kit v0.1.0 does not do this.

What it does not cover:

- A holder who acts between the case and the second transaction can still delete the line. Only approval by hand
  covers that (not run).
- It does nothing for a line that was deleted before the freeze.
- It needs the issuer's key. Without it the kit says the freeze is not complete.
- It does not reach a claimable balance with a second claimant.

## Not tried

- A holder in a liquidity pool, with this route. What a freeze does to pools is [tested separately](LIQUIDITY_POOLS.md).
- A holder that is a contract.
- A fifth step that deletes the line again after paying, which would leave nothing for `bypassed` to see.

## Run it again

```sh
bash scripts/trustline-escape.sh
```

It runs the table above. It needs the Stellar CLI, Rust, curl and python3, on Linux or WSL, and takes about 15 minutes.
It stops if any result differs from the table. Testnet resets remove the transactions linked here.
