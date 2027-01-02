# What CaseFreeze guarantees, and what it does not

CaseFreeze controls **who can freeze a holder, on what terms, and how the freeze ends**. It does not control every way a
token can move.

## What the contract enforces

It holds for calls made to the contract. "Testnet" means a script or a recorded run showed it there; every rule here
also has unit tests, unless the table says otherwise.

| Rule | Checked |
|---|---|
| Only a listed officer, signing, can open a case. Opening it switches the holder's authorization off at once | testnet |
| A holder frozen outside the rules cannot be given a case | testnet |
| An order needs two different officers | testnet |
| One officer's freeze can be lifted by anyone if no order is attached in time, and that officer cannot repeat it alone straight away | testnet |
| Only the holder can appeal, once per case, and only the reviewer can answer. The reviewer can refuse only when there is an order, and only in time | testnet |
| The reviewer cannot release a court order | testnet |
| With no answer in time, anyone can release the holder, unless the order is from a court | testnet |
| After an appeal is accepted, or a case with an order ends with its appeal unanswered, only a court order can freeze that holder for the cooldown | testnet |
| A holder with several cases stays frozen until the last one closes | unit tests only |
| The token's admin role goes back only with two officers and the reviewer, no open case and no pending hold, and only to the account that issued the token | testnet |
| Only the issuer can place a hold, and only while a case is open | testnet |
| A held holder stays stopped after the last case closes, for as long as an emergency freeze lasts, then anyone can lift the hold | testnet |

The contract has no call that moves, takes, burns or creates a holder's tokens, and none that changes its code, its
officers, its reviewer or its time limits.

## What it does not guarantee

- **That the tokens cannot move.** The freeze is a setting on the holder's line for the token:
  - offers the holder made earlier still sell, until the issuer's key sends a full revoke;
  - tokens the holder put in a liquidity pool can still be bought from it, until that same full revoke
    ([test](LIQUIDITY_POOLS.md));
  - tokens put elsewhere before the freeze are not in the line, and a second person named on a claimable balance can
    take them;
  - a holder with an empty line can delete it and add it back, until the kit's second transaction has left
    0.0000001 of the token on it, or unless the issuer approves new lines by hand
    ([test report](TRUSTLINE_ESCAPE.md));
  - pools run by contracts, burning, and spending approvals given before the freeze were not tested.
- **That anything happens on time.** An expired or unanswered freeze stays until somebody calls to release it.
- **That the issuer stays out.** The issuer's own key can still unfreeze, fully revoke, approve new lines and, if
  clawback was switched on, take tokens.
- **That a stop the issuer made on its own outlasts a case.** Closing the last case authorizes the account again,
  even if the issuer stopped it for a separate reason while the case was open, unless the issuer placed a hold. A hold
  lasts only as long as an emergency freeze ([the limits](LIMITATIONS.md)).
- **That the paper is real.** The contract stores a fingerprint. It cannot check the order, whether it is from a court,
  or whether two officers are two people. Two officers can release any open case, a court-ordered one included.
- **That `bypassed` catches everything.** It answers true only while a case is open and the holder is authorized right
  now. It does not say whether tokens left.

## Who does what

| Action | Done by |
|---|---|
| Stop the holder sending and receiving | the contract |
| Remove the holder's open offers and take them out of liquidity pools (full revoke) | the issuer's key. The kit sends it after the freeze, as a second transaction |
| Stop an empty line being deleted | the issuer's key, by paying 0.0000001 of the token onto it. The kit does this in the same second transaction (not in v0.1.0) |
| Let the token be frozen at all (`revocable`) | the issuer's account. The kit's `setup` switches it on |
| Require approval for new lines (`auth_required`) | the issuer's account, by choice. Nothing here sets or checks it |
| Approve a new line | the issuer's key |
| Approve a new vault or smart wallet, when approval is required | **nobody**, while the contract is the token's admin |
| Take tokens back | the issuer's key (clawback). CaseFreeze has no such call |
| Keep a stop of its own past a case | the issuer's key, calling `hold` (the kit's `casefreeze hold`) while the case is open |

## Should an issuer require approval?

It is not required, and it is not a free setting.

- **It stops** a frozen holder from deleting the line, adding it back and using it.
- **The issuer has to approve every new holder**, and must first check that the holder has no open case. Releasing a
  case approves the holder's line.
- **New contract holders cannot receive the token.** Approving one needs the admin's authorization, and the rules
  contract, now the admin, has no call that gives it. On testnet a vault approved before the handover kept working, and
  one deployed alongside it could not be sent the token or approved:
  `bash scripts/approval-contracts.sh`, last run on 1 January 2027.

So an issuer whose holders use smart wallets or vaults should not switch it on with CaseFreeze as it is today.
