# Limitations of what exists today

- **A freeze is not a guarantee that tokens cannot move.** A case records and applies the issuer's authorization on one
  account. It does not reach tokens the holder placed elsewhere before the freeze, such as in a claimable balance. On
  testnet, with an issuer that did not require approval for new trustlines, a holder under an open and fully revoked
  case removed the trustline, added it back, claimed 100 tokens and paid them on in one transaction. `refreeze` comes
  after the tokens have left. See [the test report](TRUSTLINE_ESCAPE.md).
- **The record does not follow tokens.** It does not show tokens leaving an account while its case is open, or a
  trustline that was removed and added again.
- **A contract freeze leaves open sell offers.** Documented Stellar behaviour. 10 tokens sold from a frozen test
  account. A full revoke by the issuer's key removes them; the contract cannot do that itself.
- **A contract freeze leaves tokens in a liquidity pool for sale.** On testnet another account bought from the pool,
  and the frozen holder took their share out, XLM included. A full revoke takes the holder out of the pool and parks
  their tokens where they cannot claim them until released ([the test](LIQUIDITY_POOLS.md)).
- **The issuer's own key still works.** The contract only detects an unfreeze, and only while a case is open. If the
  issuer has switched clawback on for its account, it can also take a holder's tokens with that key, outside any case.
  The record lists both, as far as the network's log still shows them; nothing here prevents them.
- **A release undoes a stop the issuer made on its own, unless the issuer holds the holder.** The contract can only
  read whether an account is authorized, not who stopped it, and the full revoke that finishes a freeze is the same
  operation as a revoke the issuer sends for a reason of its own. So the issuer has to say so. While a case is open it
  calls `hold` with its own signature and the fingerprint of its reason. When the last case closes, by officers, an
  appeal or a time limit, the account then stays stopped for as long as an emergency freeze lasts
  (`emergency_window`). After that anyone can call `release_held`, which authorizes it.
  - **Without a hold** the account is authorized when the last case closes, as before. On testnet a holder the issuer
    had fully revoked could pay again once two officers released the case.
  - **A hold is short on purpose.** It has no appeal and no reviewer, so it lasts only as long as one officer's freeze
    with no order. A longer stop takes a case, with an order and an appeal, which officers can open during the hold or
    after it. After a holder wins an appeal, that takes a court order.
  - **What a hold does not do.** When it has ended, `release_held` authorizes the account even if the issuer still
    means to stop it; the issuer can stop it again then. Nothing runs on a timer, so the holder stays stopped until
    somebody calls. The issuer can lift the stop sooner with its own key. A holder who deletes an empty line and adds
    it back is not stopped by a hold: only `refreeze` does that, and it needs a case.
  - An account that was already stopped before it had any open case cannot have one opened, so that stop is left alone.
  - The [kit](https://github.com/casefreeze/kit) records one with `casefreeze hold` and lifts it with
    `casefreeze release-held`. Contracts deployed before 2 January 2027 have no hold.
- **A silent reviewer releases the holder** after the answer time, unless the order is from a court. That is meant to
  protect holders, and it means an issuer has to choose a reviewer who will be there. Somebody still has to send
  `release_unanswered`: nothing runs on a timer.
- **Handing back needs the reviewer.** A reviewer who disappears, or who will not sign, keeps the issuer's admin role
  in the contract. Until it is handed back, minting through the asset contract is unreachable; the issuer's classic
  mint and clawback still work, outside any case.
- **`hand_back` gives the role only to the account that issued the token**, so a mistyped address cannot lose it. It
  also means the role cannot be moved straight to another contract. The contract cannot tell whether anybody can still
  sign for the issuer's account; the kit's `prepare-hand-back` checks that and refuses. An issuer that locks its account
  should therefore expect never to change its officers. Contracts deployed before 1 January 2027 take any address.
- **An empty trustline can be deleted and re-added** while frozen. Nothing in the contract stops it. The kit's full
  revoke leaves 0.0000001 of the token on an empty line, which stops the delete ([what that does not
  cover](TRUSTLINE_ESCAPE.md#what-the-kit-does-now)); it needs the issuer's key, comes after the case, and is not in the
  released v0.1.0. Where a line is deleted anyway, `watch` and the record report it, and an officer has to call
  `refreeze` once it is back. If the issuer requires approval for new trustlines (`auth_required`), the new line can do
  nothing until the issuer approves it, which was run on testnet. The contract does not require or check that setting,
  and an issuer that approves the new line undoes the freeze.
- **A holder who deletes the empty line before the freeze cannot be given a case**, so there is no record and no
  appeal. With an issuer that approves new lines automatically, they can add it back and take parked tokens.
- **A claimable balance with a second claimant** can be taken by that claimant while the holder's case is open (run
  on testnet).
- **A won appeal protects for a set time only** (the cooldown), and not against a court order. Officers can mark any
  order as from a court. The record shows that they did; the contract cannot check it.
- **Officers are trusted.** Two of them can freeze with a made-up order, or release a real court order early. The
  contract records who did it; it cannot check the paper.
- **Expiry is not automatic.** An unconfirmed freeze stays until somebody calls `release_expired`.
- **Nothing renews a case by itself.** Each change stores the case, what is remembered about its holder, and the
  contract for 90 days. Anyone can call `keep_alive` with the case number, but it does nothing until less than 60 days
  are left, so renew between 30 and 90 days after the last change. The kit has no command for it.
- **After that the case is archived, not lost.** Since protocol 23 the next transaction that uses an archived entry
  restores it first and pays for that ([Stellar's documentation](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival)).
  A restored entry has only the network's minimum time unless the call renews it, as every call here that changes a
  case does. The number of cases counts archived ones too. The contract's side is tested in the Soroban test
  environment, and the kit against a stand-in server. **No case has been archived on a real network**: that takes 90
  days. On testnet, on 1 January 2027, two cases and their contract were each stored for 90 days ahead.
- A holder can appeal at any time while the case is open. There is no deadline for that, only for the answer.
  There is one appeal for each case, so a holder who appeals before the order is attached cannot add to it after.
- **An officer or reviewer who is also the holder is not stopped.** An officer can withdraw their own freeze while
  it has no order, and a reviewer can answer their own appeal. Give these roles to addresses that hold none of the
  token.
- **With only two officers, one lost key is enough to get stuck.** No order can be attached, a court-ordered freeze can
  never be lifted, and the admin role can never be handed back. Name at least three.
- **Officers cannot be changed inside a contract.** The issuer takes the admin role back and sets up a new contract. That
  needs every case closed first, and a holder who won an appeal is not protected in the new contract.
- **The reviewer's address cannot be changed.** A spare key on that account covers a lost key or a handover (the kit
  signs with it, run on testnet 26 December 2026). It has to be added beforehand and is as powerful as the first. A
  reviewer who will not act, or loses every key, cannot be replaced: appeals are
  released unanswered, but the admin role cannot be handed back, so the officers cannot be changed either. The record
  shows the same address whoever holds its keys.
- **The contract compares addresses, not keys.** A reviewer can list an officer's key on their account. The kit refuses
  that at setup and when signing; other tools and the record do not check.
- **Two officer addresses can belong to one person.** The contract sees keys, not people.
- Tested only in unit tests, not on testnet: several cases at once.
- **A holder that is a contract** (a smart wallet, a vault) is frozen both ways: it cannot send or receive. Whatever
  it holds for other people is frozen with it.
- **Whether a contract can appeal depends on how it approves calls.** A smart wallet that checks its owner's signature
  itself can appeal with that signature: the freeze is on the tokens, not on the wallet. A wallet that limits which
  contracts its key may call would have to allow this one (not tested). A contract with no signer, such as a simple
  vault, can appeal only if its own code calls `appeal`; one that cannot has no appeal at all.
- Contract holders were tested with two small test contracts (unit tests, and testnet on 26 and 27 December 2026),
  **not with a passkey wallet or any wallet people use**.
- Pools run by contracts were not tested. Only Stellar's own liquidity pools were.
- A deleted trustline is checked on testnet only; the unit tests cannot reproduce it.
- Not audited.
