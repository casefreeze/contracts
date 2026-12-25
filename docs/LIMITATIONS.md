# Limitations of what exists today

- **A contract freeze leaves open sell offers.** Documented Stellar behaviour. 10 tokens sold from a frozen test
  account. A full revoke by the issuer's key removes them; the contract cannot do that itself.
- **The issuer's own key still works.** The contract only detects an unfreeze, and only while a case is open.
- **Handing back needs the reviewer.** A reviewer who disappears, or who will not sign, keeps the issuer's admin role
  in the contract. Until it is handed back, minting through the asset contract is unreachable; the issuer's classic
  mint and clawback still work, outside any case.
- **An empty trustline can be deleted and re-added** while frozen, and the new one is not frozen. Nothing stops it
  by itself: an officer has to call `refreeze`. An issuer that requires authorization for new trustlines would likely
  close this (not tested).
- **Officers are trusted.** Two of them can freeze with a made-up order, or release a real court order early. If
  they mark a made-up order as from a court, an appeal does not stop them taking the tokens; only the notice period
  delays it. The contract records who did it; it cannot check the paper.
- **Taken tokens do not come back.** An appeal accepted after a clawback releases the freeze only.
- **Tokens on sale cannot be taken** until a full revoke removes the offer. A trustline made before the issuer
  switched clawback on can never be clawed back (documented Stellar behaviour, not tested by us).
- **Expiry is not automatic.** An unconfirmed freeze stays until somebody calls `release_expired`.
- A case is kept 90 days from its last renewal. After that it is archived (it can be restored, it is not lost), and
  nothing renews it automatically yet.
- Appeals have no deadline. Lost officer keys are not handled.
- Tested only in unit tests, not on testnet: one officer withdrawing, several cases at once, an appeal under a court order not delaying a clawback.
- Not tested at all: contract accounts as holders, liquidity pools.
- A deleted trustline is checked on testnet only; the unit tests cannot reproduce it.
- Not audited.
