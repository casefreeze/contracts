# Product requirements

## What we are building

CaseFreeze: rules, tools and a public record for freezing and taking back regulated tokens on Stellar.

## Who it is for

| Person | What they need |
|---|---|
| Issuer's compliance team (small tokenised funds, smaller stablecoin issuers) | act fast, show later that they followed their own rules |
| Holder | know why, know how to object, know when it ends |
| Wallet or app support | tell a user why a transfer fails |
| Investor or auditor looking at an asset | see how often the issuer freezes and whether it goes around its rules |

**No issuer has asked for this.** That is the biggest open question, and nothing here should claim otherwise.

## Why now

- US law (GENIUS Act, Public Law 119-27) requires payment stablecoin issuers to be able to freeze, burn or seize on a
  lawful order, and says that order must be open to judicial or administrative review. **It does not require an
  issuer to run an appeal process.** We are not a way to comply with that law.
- Press reports say Circle froze 16 USDC wallets in March 2026, critics said several were unrelated, and some were
  later restored. We found no published appeal process for issuer freezes.
- Stellar has freeze and clawback built in, and carries a growing amount of tokenised assets.

## What it must do

| Id | Requirement | State |
|---|---|---|
| FR-1 | Only named officers can freeze, with a reason fingerprint | done in proof |
| FR-2 | A second officer is needed to keep a freeze | done in proof |
| FR-3 | An unconfirmed freeze can be lifted after a limit, and one officer cannot repeat it to get around the limit | done in proof |
| FR-4 | The holder can appeal; a reviewer who is not an officer answers | done in proof |
| FR-5 | A freeze also stops tokens already offered for sale | tested by hand, not in a tool |
| FR-6 | Anyone can list cases and their state without trusting our servers | contract done, record page not started |
| FR-7 | Going around the contract is visible | done in proof |
| FR-8 | Clawback only under a case that has an order, after a notice period | done in proof |
| FR-9 | The issuer can take the freeze power back, with more than one signature | not started |
| FR-10 | The reviewer cannot overturn a court order | done in proof |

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

**What edge cases are we missing?** A holder with no balance removing and re-adding the token; a holder that is a contract; tokens sitting in a liquidity pool; a reviewer who never answers; lost
officer keys; a testnet reset.

**What is overengineered?** For now: an on-chain registry of issuers, voting among reviewers, encrypted case files,
our own server or database. None is built until a real need shows.

## How we will know it works

Anyone can run one command and watch a freeze, a refused send, an appeal and a release on testnet, then open the
public record and see the same case.
