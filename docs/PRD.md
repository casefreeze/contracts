# Product requirements

## What we are building

CaseFreeze: rules, tools and a public record for freezing regulated tokens on Stellar.

## Who it is for

| Person | What they need |
|---|---|
| Issuer's compliance team (small tokenised funds, smaller stablecoin issuers) | act fast, show later that they followed their own rules |
| Holder | know why, know how to object, know when it ends |
| Wallet or app support | tell a user why a transfer fails |
| Investor or auditor looking at an asset | see how often the issuer freezes, and what can be seen of it going around its rules |

**No issuer has asked for this.** That is the biggest open question, and nothing here should claim otherwise.

## Why now

- US law (GENIUS Act, Public Law 119-27) requires payment stablecoin issuers to be able to freeze, burn or seize on a
  lawful order, and says that order must be open to judicial or administrative review. **It does not require an
  issuer to run an appeal process.** We are not a way to comply with that law.
- **Large issuers do not promise holders an appeal.** Circle's
  [December 2026 policy](https://6778953.fs1.hubspotusercontent-na1.net/hubfs/6778953/Blog%20Posts/Circle%20Stablecoin%20Access%20Denial%20Policy_pdf.pdf)
  says when it may freeze an address and when it may lift a freeze, but gives the holder no way to ask for one to be
  lifted. [Paxos's terms](https://www.paxos.com/terms-and-conditions/stablecoin-terms-conditions/) let it freeze at
  its sole discretion and do not mention an appeal.
- **Freezes seldom end.** Of 4,163 addresses Tether froze in 2025, 150 (3.6%) were released by the end of that year,
  [BlockSec counted](https://blocksec.com/blog/usdt-freeze-stablecoin-compliance-guide). That does not say how many
  were wrong: many are likely to be scams. It says how much rests on the first decision.
- **Freezes are disputed.** In March 2026 Circle froze 16 business wallets. An on-chain investigator said they were
  unrelated to each other, and one was
  [restored after public criticism](https://www.theblock.co/news/business/2026-03-25-circle-unfreezes-usdc-395190).
- **On Stellar this is early.** Freeze and clawback are built in, but freezes are rare: in about eight days up to 28
  December 2026 we counted at most 92 on the main network that were not part of an ordinary transfer. The time to
  agree on fair rules is before there are many.

Read on 28 December 2026. These are other companies' tokens on other networks as well as Stellar, named as examples
only. None of them has any link to CaseFreeze.

## What it must do

| Id | Requirement | State |
|---|---|---|
| FR-1 | Only named officers can freeze, with a reason fingerprint | works on testnet |
| FR-2 | A second officer is needed to keep a freeze | works on testnet |
| FR-3 | An unconfirmed freeze can be lifted after a limit, and one officer cannot repeat it to get around the limit | works on testnet |
| FR-4 | The holder can appeal; a reviewer who is not an officer answers | works on testnet |
| FR-5 | A freeze also stops tokens already offered for sale | works on testnet: the kit's `freeze` sends the second step, which needs the issuer's key |
| FR-6 | Anyone can list cases and their state without trusting our servers | works on testnet: the [record](https://casefreeze.github.io/record/) is online, and anyone can run the program that makes it |
| FR-7 | Some ways of going around the contract can be seen | works on testnet: `watch` and the record say when a holder under an open case can send or has deleted the trustline, and the record lists some things done with the issuer's key, as far as the network's log still shows them. Where tokens went is not followed |
| FR-8 | Clawback only under a case that has an order, after a notice period | dropped, 27 December 2026: see [ROADMAP](../ROADMAP.md) 1.5 |
| FR-9 | The issuer can take the freeze power back, with more than one signature | works on testnet: the kit's `prepare-hand-back` |
| FR-10 | The reviewer cannot overturn a court order | works on testnet |
| FR-11 | Closing a case does not at once undo a stop the issuer made for its own reason | works on testnet, when the issuer records a hold |

## What it is not

- Not a court and not legal advice. A lawful order outranks the reviewer.
- Not identity checking. That is a separate job (who may hold a token).
- Not for mainnet until someone independent has reviewed it.
- No personal data or document text on-chain, only fingerprints.

## Nearest projects

GitHub keyword search on 25 December 2026, so a lower bound: nothing found for freeze appeals or lawful orders.
Nearby work: `noegng/clawcap` (caps payroll clawback), `mubudot/freeze-preview` (shows what a freeze will change),
`bitnormie01/issuer-fire-drill` (rehearses incident controls), `otavioturatti/warrant` and `OoJae/warrant` (viewing
confidential transfers). We make no claim to be first.

## Hard questions

**What would break?** See [ARCHITECTURE.md](ARCHITECTURE.md#what-can-break). The biggest open ones: the issuer's own
key still works, and a complete freeze takes two transactions.

**What edge cases are we missing?** Wallets people use that are contracts, such as passkey wallets, and pools run by
contracts: neither is tested. A reviewer who will not act cannot be replaced. A testnet reset removes every
example. The rest are in [LIMITATIONS.md](LIMITATIONS.md).

**What is overengineered?** For now: an on-chain registry of issuers, voting among reviewers, encrypted case files,
our own server or database. None is built until a real need shows.

## How we will know it works

Anyone can run one command and watch a freeze, a refused send, an appeal and a release on testnet, then open the
public record and see the same case.
