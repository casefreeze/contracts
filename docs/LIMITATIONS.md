# Limitations of what exists today

- **A contract freeze leaves open sell offers.** Documented Stellar behaviour. 10 tokens sold from a frozen test
  account. A full revoke by the issuer's key removes them; the contract cannot do that itself.
- **The issuer's own key still works.** The contract only detects an unfreeze, and only while a case is open.
- **The hand-over is one way.** No function returns the admin role. Mint and clawback through the asset contract are
  unreachable; the issuer's classic mint and clawback still work.
- **Officers are trusted.** Two of them can freeze with a made-up order, or release a real court order early. The
  contract records who did it; it cannot check the paper.
- **Expiry is not automatic.** An unconfirmed freeze stays until somebody calls `release_expired`.
- Case storage is not kept alive. Appeals have no deadline. Lost officer keys are not handled.
- Tested only in unit tests, not on testnet: one officer withdrawing, an appeal that is refused, several cases at once.
- Not tested at all: contract accounts as holders, liquidity pools, clawback with open offers, removing and re-adding
  the trustline.
- Not audited.
