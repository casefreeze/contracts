# Essentials

- The contract is the admin of one Stellar asset contract. One deployment per asset.
- One officer can freeze. Keeping it needs a second officer and an order fingerprint.
- Unconfirmed freezes expire. Ordered ones never expire on their own.
- One officer cannot repeat a freeze on the same holder until the window plus cooldown has passed.
- The reviewer cannot release a court order.
- The reviewer cannot uphold a freeze that has no order. Their time starts once there is both an appeal and an order.
- A reviewer who does not answer an appeal in time cannot keep the holder frozen, except under a court order.
- The contract freezes and releases. It never takes a holder's tokens.
- A holder has at most one open case that is not from a court, and stays frozen while any of their cases is open.
- After a won appeal only a court order can freeze the holder, until the cooldown has passed. One officer alone can
  never grant that protection.
- A case must always be closable, even if the holder deleted the trustline.
- The admin role goes back only with two officers and the reviewer, no case open, and only to the token's issuer.
- Officers, reviewer and time limits never change. Changing them means handing back and a new contract.
- The reviewer is not an officer.
- Never release someone the contract did not freeze.
- Closing the last case authorizes the holder, unless the issuer holds them. Only the issuer can hold, only while a
  case is open. A hold lasts as long as an emergency freeze, and no hand-back happens while one is pending.
- A complete freeze is two transactions: contract freeze, then full revoke by the issuer key.
- Only fingerprints on-chain. No names, no document text.
- No server, no database, no Horizon.
- Testnet only.
- Any change updates ROADMAP.md.
