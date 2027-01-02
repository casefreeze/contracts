# Architecture

## Pieces

```mermaid
flowchart LR
    I[Issuer officers] --> K[kit]
    H[Holder] --> K
    K --> C[contracts: case rules]
    C -->|admin of| A[Stellar asset contract]
    K -->|full revoke, issuer key| T[holder's trustline]
    R[record page] -->|reads| C
    R -->|reads| T
```

No server and no database. The record is made by reading the chain through Stellar RPC, and says when it was read.

## Stack

| Part | Choice |
|---|---|
| Contract | Rust, soroban-sdk 28.0.0 |
| Kit | Go, `github.com/stellar/go-stellar-sdk` |
| Record page | Go program that reads the chain and writes plain web pages |

Nothing depends on Horizon, which Stellar's docs say is on its way out. The design does not replace anything.

## Data model

One contract per asset.

```text
Config  token, officers[], reviewer, emergency_window, cooldown, answer_time
Next    number of the next case
Case(n) holder, opened_by, reason, order?, court, ordered_at, expires_at, appeal?, decision?, ending, opened_at, appealed_at,
        closed_at
Standing(holder)      open cases, the one not from a court, and until when a won appeal protects them
BlockedUntil(holder)  until when one officer alone cannot freeze them again
```

Cases are numbered from 1, so a reader asks `case_count` and then reads each one. The dates are on the case
itself, so showing the cases needs no event history, which public RPC servers keep only briefly. Seeing what the issuer
did with its own key does: the token's contract logs every freeze, unfreeze and take-back, whoever did it. The record
reads that log and carries what it found from one reading to the next.

## Calls

| Call | Who signs | State |
|---|---|---|
| `freeze` | one officer | built |
| `freeze_with_order` | two officers | built |
| `confirm` | a different officer | built |
| `release_expired` | nobody | built |
| `withdraw` | one officer, only before an order | built |
| `release` | two officers | built |
| `appeal` | the holder | built |
| `decide` | the reviewer | built |
| `release_unanswered` | nobody, once the reviewer's time has passed | built |
| `hold` | the token's issuer, only while a case is open | built |
| `release_held` | nobody, once a hold's time has passed | built |
| `keep_alive` | anyone | built |
| `config`, `case`, `case_count`, `open_cases`, `held`, `bypassed` | nobody, read only | built |
| `refreeze` | one officer, open case only | built |
| `hand_back` | two officers and the reviewer, no case open, no hold pending; the role goes to the token's issuer only | built |

## What one person cannot do

- Keep a freeze: without a second officer's order it expires.
- Repeat it: after `freeze`, one officer cannot freeze that holder again until the window plus the cooldown has
  passed. Two officers with an order always can.
- Lift an ordered freeze: that takes two officers, or the reviewer on an appeal.
- Overturn a court order: the reviewer's disagreement is recorded, the freeze stays.

## What a won appeal is worth

- **One open case.** A holder has at most one that is not from a court, so a second case cannot be waiting behind the
  appeal. One that ran out without an order is closed when the next one opens.
- **No starting again.** After the reviewer accepts an appeal, only a court order can freeze that holder until the
  cooldown has passed. So can releasing an ordered freeze before the reviewer answers.
- **Not one officer's gift.** A freeze without an order cannot protect anybody unless the reviewer accepts the appeal,
  or one officer could shield a friend by freezing them and taking it back.

## The reviewer has a time limit

The reviewer can uphold a freeze only once it has an order. A holder can appeal as soon as they are frozen, but
there is nothing to judge until the order is there, and each case has one appeal. The reviewer can accept it at any
time.

`answer_time` seconds after there is both an appeal and an order, if there is no answer and the order is not from a
court, anyone can call `release_unanswered`. From then on the reviewer can still accept the appeal, but can no longer
uphold the freeze, and an officer cannot apply it again.

## The issuer's hold

The issuer's own key can stop an account outside any case, and the token does not say who stopped it. Closing the last
case would undo that stop, so the issuer can say it was made: `hold`, with a reason fingerprint, while a case is open.
The last case then closes without authorizing the account, and `release_held` does it `emergency_window` seconds later.
The time starts at that close, not when the hold is placed, since nobody knows how long a case will take.

A hold is the one stop with no appeal, so it is as short as the other one, an emergency freeze, and takes no new setting.
Anything longer is a case. [The limits](LIMITATIONS.md).

## What the contract cannot do

- **Change its own people or times.** Officers, reviewer and time limits are set once. To change them, close the open
  cases, take the admin role back with `hand_back`, and set up a new contract. The old cases stay readable in the old
  one. A won appeal does not protect the holder in the new one.
- **Take tokens.** There is no call for it. An issuer whose account has clawback switched on can still take tokens
  back with its own key. That is outside every rule here. The record lists it if a reading is made
  while the network's log still holds it.

Both were built, then taken out on 27 December 2026 ([ROADMAP](../ROADMAP.md) 1.5 and 1.6). Error numbers 15 to 18
belonged to them and are not used again.

## A complete freeze

1. `freeze` on the contract. While the trustline stays frozen, the holder cannot send the tokens in it, but offers they
   made earlier can still sell them.
2. The issuer's key sends a **full revoke** (clear both authorization flags) on the holder's trustline. This removes
   open sell offers. A contract transaction cannot carry this second operation, so the kit sends two transactions.
   If the line is empty, the same transaction also pays 0.0000001 of the token onto it, because a holder may delete an
   empty line and the freeze with it. The contract does not do this: a holder can fill their line with an offer to buy,
   which blocks the payment until the full revoke has removed the offer ([test report](TRUSTLINE_ESCAPE.md)).
3. The kit's `watch` reads the holder's trustline and reports a freeze whose offers may still be open, a holder who can
   send, and a holder who has deleted the trustline.

Between steps 1 and 2 there are a few seconds where an open offer can still be taken, and an empty line deleted.

A full revoke is harsher than a freeze: it also pulls the holder out of liquidity pools (documented Stellar
behaviour, [tested on testnet](LIQUIDITY_POOLS.md)), and releasing the case does not put offers back. We still do it at once, because tokens
that leave cannot be called back, while a removed offer can be placed again.

## What can break

| Risk | Plan |
|---|---|
| Issuer uses its own key | the record shows some of it, from what the network's log still holds; a setup where the issuer account needs two officers is not built |
| Only step 1 of a freeze is sent | `watch` and the record both say the freeze is not complete |
| Case storage expires and is archived | kept 90 days from a change; anyone can renew with `keep_alive` once under 60 days are left |
| Holder with zero balance removes and re-adds the token | the kit's full revoke leaves 0.0000001 on the line; before that, `watch` reports the missing trustline, then a bypass once it is back: `refreeze` |
| Holder then brings back tokens placed elsewhere and sends them | not prevented by the contract; the 0.0000001, or an issuer that approves new trustlines by hand, closes the holder's own route, see [TRUSTLINE_ESCAPE.md](TRUSTLINE_ESCAPE.md) |
| Release fails because the trustline is gone | happened on testnet; the case now closes |
| An expired freeze stays in place until somebody calls `release_expired` | anyone can; `watch` and the record say so |
| Two officers enter a fingerprint for an order that does not exist | the contract cannot tell; the record shows who |
| Two officers release a court-ordered freeze early | the contract cannot check the court; the record shows who |
| Reviewer never answers | anyone can release the holder after `answer_time`; court orders excepted |
| An officer loses a key or leaves | two others can still do everything two officers do; so appoint at least three |
| The reviewer loses a key | a spare key on the same account, added beforehand; the address stays the same |

## Security notes

Testnet only. Not audited. Officers and the reviewer are trusted people: the contract limits and records them, it
cannot make them honest.
