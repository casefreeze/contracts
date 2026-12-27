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
Config  token, officers[], reviewer, emergency_window, cooldown, notice, answer_time
Next    number of the next case
Case(n) holder, opened_by, reason, order?, court, ordered_at, taken, expires_at, appeal?, decision?, ending, opened_at,
        appealed_at, closed_at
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
| `clawback` | two officers, see below | built |
| `keep_alive` | anyone | built |
| `config`, `case`, `case_count` | nobody, read only | built |
| `refreeze` | one officer, open case only | built |
| `hand_back` | two officers and the reviewer, no case open | built |
| `rotate_officers` | two officers, the reviewer and everyone who joins | built |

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
uphold the freeze, and an officer cannot apply it again. An unanswered appeal keeps blocking a clawback until the case
is closed.

## Changing officers

`rotate_officers` takes the whole new list, so everyone who signs sees exactly who will be an officer.

- Two current officers and the reviewer sign. So does everyone who joins: with a wrong address in a list of two, no
  two officers could ever act again.
- The list follows the same rules as at setup: at least two officers, nobody twice, and not the reviewer.
- It works while cases are open. They carry on under the new list, and a new officer does not get around the time
  limit on freezing the same holder again.
- Somebody who leaves or loses a key does not have to sign, as long as two other officers can.

## Taking tokens back

Clawback cannot be undone, so it has more conditions than a freeze:

1. The case has an order.
2. The notice period has passed since the order was attached. The holder is frozen during it, so the tokens cannot
   leave while everyone waits.
3. No appeal is waiting for an answer. A court order is not held up by this, because the reviewer cannot overrule it.

The case stays open afterwards and records the total taken. The contract cannot take tokens that are offered for
sale; a full revoke by the issuer removes the offer first. It also cannot take anything from a trustline made before
the issuer switched clawback on.

## A complete freeze

1. `freeze` on the contract. The holder can no longer send.
2. The issuer's key sends a **full revoke** (clear both authorization flags) on the holder's trustline. This removes
   open sell offers. A contract transaction cannot carry this second operation, so the kit sends two transactions.
3. The kit's `watch` reads the trustline flags and reports a freeze whose offers may still be open.

Between steps 1 and 2 there are a few seconds where an open offer can still be taken.

A full revoke is harsher than a freeze: it also pulls the holder out of liquidity pools (documented Stellar
behaviour, not tested by us), and releasing the case does not put offers back. We still do it at once, because tokens
that leave cannot be called back, while a removed offer can be placed again.

## What can break

| Risk | Plan |
|---|---|
| Issuer uses its own key | the record shows it, from the network's log; a setup where the issuer account needs two officers is not built |
| Only step 1 of a freeze is sent | `watch` reports it as incomplete; the record does not yet |
| Case storage expires and is archived | kept 90 days from a change; anyone can renew with `keep_alive` |
| Holder with zero balance removes and re-adds the token | happens on testnet; reported as a bypass, `refreeze` |
| Release fails because the trustline is gone | happened on testnet; the case now closes |
| An expired freeze stays in place until somebody calls `release_expired` | anyone can; `watch` and the record say so |
| Two officers enter a fingerprint for an order that does not exist | the contract cannot tell; the record shows who |
| Two officers release a court-ordered freeze early | the contract cannot check the court; the record shows who |
| Reviewer never answers | anyone can release the holder after `answer_time`; court orders excepted |
| An officer loses a key or leaves | `rotate_officers`, if two others can still sign; so appoint at least three |
| The reviewer loses a key | a spare key on the same account, added beforehand; the address stays the same |

## Security notes

Testnet only. Not audited. Officers and the reviewer are trusted people: the contract limits and records them, it
cannot make them honest.
