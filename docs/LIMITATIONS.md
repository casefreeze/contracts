# Limitations of what exists today

- **A contract freeze leaves open sell offers.** Documented Stellar behaviour. 10 tokens sold from a frozen test
  account. A full revoke by the issuer's key removes them; the contract cannot do that itself.
- **The issuer's own key still works.** The contract only detects an unfreeze, and only while a case is open.
- **A silent reviewer releases the holder** after the answer time, unless the order is from a court. That is meant to
  protect holders, and it means an issuer has to choose a reviewer who will be there. Somebody still has to send
  `release_unanswered`: nothing runs on a timer.
- **Handing back needs the reviewer.** A reviewer who disappears, or who will not sign, keeps the issuer's admin role
  in the contract. Until it is handed back, minting through the asset contract is unreachable; the issuer's classic
  mint and clawback still work, outside any case.
- **An empty trustline can be deleted and re-added** while frozen, and the new one is not frozen. Nothing stops it
  by itself: an officer has to call `refreeze`. An issuer that requires authorization for new trustlines would likely
  close this (not tested).
- **A won appeal protects for a set time only** (the cooldown), and not against a court order. Officers can mark any
  order as from a court. The record shows that they did; the contract cannot check it.
- **Officers are trusted.** Two of them can freeze with a made-up order, or release a real court order early. If
  they mark a made-up order as from a court, an appeal does not stop them taking the tokens; only the notice period
  delays it. The contract records who did it; it cannot check the paper.
- **Taken tokens do not come back.** An appeal accepted after a clawback releases the freeze only.
- **Tokens on sale cannot be taken** until a full revoke removes the offer. A trustline made before the issuer
  switched clawback on can never be clawed back (documented Stellar behaviour, not tested by us).
- **Expiry is not automatic.** An unconfirmed freeze stays until somebody calls `release_expired`.
- A case is kept 90 days from its last renewal. After that it is archived (it can be restored, it is not lost), and
  nothing renews it automatically yet.
- A holder can appeal at any time while the case is open. There is no deadline for that, only for the answer.
  There is one appeal for each case, so a holder who appeals before the order is attached cannot add to it after.
- **An officer or reviewer who is also the holder is not stopped.** An officer can withdraw their own freeze while
  it has no order, and a reviewer can answer their own appeal. Give these roles to addresses that hold none of the
  token.
- **With only two officers, one lost key is enough to get stuck.** Changing officers takes two of them. With three
  or more, one can be replaced.
- **Adding an officer needs the kit.** The Stellar CLI cannot sign for somebody inside a list. The kit's
  `prepare-officers`, `approve-officers` and `submit-officers` can, and ran on testnet (26 December 2026). The file
  goes from signer to signer in turn; copies signed separately cannot be joined.
- **The reviewer's address cannot be changed.** A spare key on that account covers a lost key or a handover (the kit
  signs with it, run on testnet 26 December 2026). It has to be added beforehand and is as powerful as the first. A
  reviewer who will not act, or loses every key, cannot be replaced: appeals are released unanswered, but the officers cannot be changed
  and the admin role cannot be handed back. The record shows the same address whoever holds its keys.
- **The contract compares addresses, not keys.** A reviewer can list an officer's key on their account. The kit refuses
  that at setup and when signing; other tools and the record do not check.
- **A new key can belong to the same person.** An officer who freezes and is then given a new key could confirm their
  own freeze with it. The contract sees keys, not people.
- Tested only in unit tests, not on testnet: one officer withdrawing, several cases at once, an appeal under a court order not delaying a clawback.
- **A holder that is a contract** (a smart wallet, a vault) is frozen both ways: it cannot send or receive. Whatever
  it holds for other people is frozen with it.
- **Whether a contract can appeal depends on how it approves calls.** A smart wallet that checks its owner's signature
  itself can appeal with that signature: the freeze is on the tokens, not on the wallet. A wallet that limits which
  contracts its key may call would have to allow this one (not tested). A contract with no signer, such as a simple
  vault, can appeal only if its own code calls `appeal`; one that cannot has no appeal at all.
- Contract holders were tested with two small test contracts (unit tests, and testnet on 26 and 27 December 2026),
  **not with a passkey wallet or any wallet people use**.
- Not tested at all: liquidity pools.
- A deleted trustline is checked on testnet only; the unit tests cannot reproduce it.
- Not audited.
