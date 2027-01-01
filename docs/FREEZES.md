# What a freeze on Stellar does, and does not do

A company that issues a token on Stellar can stop one account from using that token. This page says what that means in
practice, for issuers, holders, wallets and anyone checking on them.

Each statement is marked by where it comes from: **tested** means we ran it on testnet, and **Stellar docs** means it
is what Stellar documents and we have not tried it.

## Who can freeze

- Only the token's issuer, or a contract the issuer has handed that power to. The issuer needs its "revocable" setting
  switched on ([Stellar docs](https://developers.stellar.org/docs/tokens/control-asset-access)).
- An issuer that makes its settings permanent without that one can never switch it on (Stellar docs).
- A freeze covers one token for one account. The holder's XLM still moved (tested), and XLM has no issuer to freeze it.

## Two strengths of freeze

Stellar has a lighter and a heavier one, and the difference matters.

- **The token contract's freeze.** This is what a contract can do, including [CaseFreeze](../README.md). Stellar calls
  the state it leaves "authorized to maintain liabilities".
- **The full revoke.** Only the issuer's own key can do it.

### After the token contract's freeze (tested)

| Someone tries to | Result |
|---|---|
| Send the token, as the holder | refused |
| Send the token to the holder, as another account or as the issuer | refused |
| Offer the token for sale again | refused |
| Put the token in a claimable balance | refused |
| Delete the holder's line for the token while it has a balance | refused, as for any account |
| Send XLM, as the holder | allowed |
| **Buy tokens the holder put in a liquidity pool** | **allowed** |
| **Buy from a sale the holder offered before the freeze** | **allowed: 10 tokens left the frozen account** |

So this freeze is not complete by itself. Anything already offered for sale, or put in a liquidity pool, can still be
bought.

In this state a holder can also take their share out of a liquidity pool (tested, [pools](LIQUIDITY_POOLS.md)). Stellar
documents that they can cancel their offers
([Stellar docs](https://developers.stellar.org/docs/tokens/control-asset-access)).

### After the full revoke as well (tested)

- The holder's open offer was removed.
- A holder in a liquidity pool was taken out of it, and could not claim the tokens while the freeze stood
  ([pools](LIQUIDITY_POOLS.md)).
- The holder could not send the token while the trustline stayed revoked. The revoke is on that trustline, not on the
  account: see [tokens placed elsewhere](#what-a-freeze-does-not-do).

When the freeze was lifted, the holder could send again. **The removed offer did not come back.**

## What a freeze does not do

- **It does not take the tokens.** Neither the freeze nor the full revoke does. Taking them back is a separate act,
  called clawback, sent with the issuer's own key. It only works on an account that started holding the token after the
  issuer switched clawback on
  ([Stellar docs](https://developers.stellar.org/docs/build/guides/transactions/clawbacks)). On such an account the
  issuer could claw tokens back while it was fully revoked (tested).
- **It does not end by itself.** It stays until the issuer, or the contract it handed the power to, lifts it.
- **It does not say why.** The network records that it happened, not the reason, who else agreed, or how the holder can
  object.
- **It does not always stay.** A frozen holder with no balance could delete the token's line and add it back, and the
  new one was not frozen (tested). If the issuer requires approval for new lines, the new one can do nothing until the
  issuer approves it (tested). An issuer can also leave 0.0000001 of the token on an empty line, which the holder then
  cannot delete; CaseFreeze's kit does this with its full revoke (tested).
- **It does not reach tokens placed elsewhere.** A holder under a full revoke with nothing on the line removed it,
  added it back,
  claimed 100 tokens from a claimable balance made before the freeze and sent them on, in one transaction (tested; the
  issuer did not require approval for new lines). Where a balance had a second claimant, that person took it while the
  holder was frozen (tested). So a freeze is not a guarantee that tokens cannot move.
  [The test report](TRUSTLINE_ESCAPE.md) has each case and its transaction.

## Holders that are contracts

A contract that holds the token, such as a shared vault, is frozen both ways: it cannot send or receive, and whatever
it holds for other people is frozen with it. A smart wallet that checks its owner's signature can still sign an
appeal under CaseFreeze, because the freeze is on the tokens and not on the wallet. We tested this with two small test
contracts, not with a wallet people use. Pools run by contracts were not tested.

## What CaseFreeze adds, and what it cannot

CaseFreeze puts the freeze power in a contract. A freeze then has a reason, needs a second officer to stay, lifts if
nobody confirms it, can be appealed and has a public page. It does not change what a freeze can do on the network. The
issuer's own key still works, and nothing here stops it. While an account with an open case can send again, the record
says so.
CaseFreeze runs on testnet only and has not been audited. See [LIMITATIONS.md](LIMITATIONS.md).

## Check it yourself

```sh
bash scripts/freeze-facts.sh
```

It makes throwaway testnet accounts and a test token, tries each row above and stops if any result differs. It needs
the Stellar CLI, curl, python3, and Linux or WSL. Last run: 27 December 2026. The results for a deleted line and for
contract holders come from [`scripts/testnet.sh`](../scripts/testnet.sh) and the kit's
[`testnet-holder.sh`](https://github.com/casefreeze/kit/blob/main/scripts/testnet-holder.sh). The results for a new line
under approval and for tokens placed elsewhere come from
[`scripts/trustline-escape.sh`](../scripts/trustline-escape.sh), last run on 1 January 2027.
