<p align="center"><img src="https://raw.githubusercontent.com/casefreeze/.github/main/profile/logo.svg" alt="CaseFreeze logo" width="128"></p>

# CaseFreeze: due process for token freezes on Stellar

[![Built for Stellar](https://img.shields.io/badge/built%20for-Stellar-000000?logo=stellar&logoColor=white)](https://stellar.org)
[![Soroban](https://img.shields.io/badge/smart%20contract-Soroban-7B61FF)](https://developers.stellar.org/docs/build/smart-contracts/overview)
![Rust](https://img.shields.io/badge/written%20in-Rust-b7410e)
[![CI](https://github.com/casefreeze/contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/casefreeze/contracts/actions/workflows/ci.yml)
[![Documentation](https://img.shields.io/badge/read-documentation-blue)](docs/README.md)
[![Try it](https://img.shields.io/badge/try%20it-in%20your%20browser-brightgreen)](https://casefreeze.github.io/record/try/)

**Documentation:** [Why this exists](#why-this-exists) · [What you get](#what-you-get) · [What it is and isn't](#what-it-is-and-what-it-isnt) · [All documents](docs/README.md) · [What a freeze does](docs/FREEZES.md) · [Architecture](docs/ARCHITECTURE.md) ·
[Limitations](docs/LIMITATIONS.md) · [Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md)

**Built for Stellar.** A Soroban smart contract, written in Rust, that gives the freeze of a Stellar token a reason, a
second officer, an end and an appeal. Testnet only. Not audited.

**[Try it yourself in your browser](https://casefreeze.github.io/record/try/):** be the holder, get frozen, appeal.

[See example cases on the public record](https://casefreeze.github.io/record/) ·
[Follow one case, start to finish](#one-case-start-to-finish)

## Why this exists

An issuer of a regulated token on Stellar can freeze a holder's money with one signed transaction.
The network records that it happened. It does not record why, who else agreed, when it ends, or how the holder can
object. A holder frozen by mistake can only send an email and wait.

Freezes also seldom end. Of 4,163 addresses Tether froze in 2025, 150 (3.6%) had been released by the end of that year,
[by BlockSec's count](https://blocksec.com/blog/usdt-freeze-stablecoin-compliance-guide). That is another company's token
on other networks, and many of those addresses may well be scams. It shows how much rests on the first decision.
[More, with sources](docs/PRD.md#why-now).

## What you get

The issuer hands the freeze power to a contract. From then on, a freeze made through it is a **case**:

- **A reason**, stored as a fingerprint of the issuer's document.
- **Two people.** One officer can freeze at once in an emergency. A second must attach an order to keep it.
- **An end.** An emergency freeze that nobody confirms can be lifted by anyone after a time limit, and one officer
  cannot simply freeze again.
- **An appeal.** The holder files it, and a named reviewer answers it. The reviewer cannot uphold a freeze before
  there is an order, and from then has a set time, after which anyone can release the holder. A court order stays with
  the court. A holder who wins cannot simply be frozen again: for a set time that takes a court order.
- **The issuer's own stop is not lost by accident.** If the issuer also stops a holder for a reason of its own, it can
  record a hold, and closing the case then leaves the account stopped for a short, set time.
- **A way out.** The issuer gets the power back with two officers and the reviewer, once no case is open.
- **Nothing more than freezing.** The contract cannot take a holder's tokens. Its officers, reviewer and time limits
  never change; to change them, the issuer takes the power back and sets up a new contract.
- **A public record** of every case opened through one CaseFreeze contract. It also lists some things the issuer does outside the rules with its own key, as
  far as the network's log still shows them: freezing with no case, letting a frozen account go, or taking tokens back.

```mermaid
stateDiagram-v2
    [*] --> Emergency: one officer freezes
    [*] --> Ordered: two officers freeze with an order
    Emergency --> Ordered: second officer attaches the order
    Emergency --> Closed: withdrawn, or time runs out
    Ordered --> Closed: two officers release
    Ordered --> Closed: reviewer accepts an appeal, or does not answer in time (not a court order)
```

## What makes it different

Compared with an issuer freezing with its own key:

- **The rules are enforced by a contract,** not written in a policy page: who can freeze, how long an unconfirmed freeze
  lasts, who answers an appeal and by when.
- **The holder has a say,** with a deadline on the reviewer.
- **Anyone can check it.** The public record is read from the network, with no key and no server of ours to trust.
- **No new token.** It works with a Stellar asset whose issuer can already freeze (the "revocable" setting), and the
  issuer can take the power back.

## What it is, and what it isn't

It is rules, tools and a public record for freezing a regulated token on Stellar.

It is **not**:

- a guarantee that frozen tokens cannot move: [what a freeze does not stop](#what-a-freeze-does-not-stop);
- a limit on the issuer's own key: the issuer can still act outside the contract, and the record shows only some of it;
- a court or legal advice: a lawful order outranks the reviewer, and using it does not make an issuer compliant with
  any law;
- identity checking;
- ready for real money: testnet only, and not for mainnet until someone independent has reviewed it.

## One case, start to finish

An issuer freezes a holder, the holder appeals, and the reviewer agrees with the holder. It is
[case 2 on the public record](https://casefreeze.github.io/record/case/2/), made up and run on testnet.

To watch the same story happen, clone this repository and the kit side by side and run `bash scripts/demo.sh` in the
kit ([what it needs](https://github.com/casefreeze/kit#see-it-in-one-command)).

`casefreeze` is the command line from the [kit](https://github.com/casefreeze/kit):
run `go run ./cmd/casefreeze` from the kit folder. (The
[v0.1.0 download](https://github.com/casefreeze/kit/releases/tag/v0.1.0) was made for the contract before 27 December
2026.) Each person has only their own keys. `C...` is the contract, `G...` an account and `N` the
case number.

**Once, before any freeze: the issuer sets the token up**, naming the officers, a reviewer for appeals and the time
limits. Name three officers or more: two is the least the contract takes, and with two, one lost key can leave a case
stuck. `casefreeze.wasm` is this repository built with `stellar contract build`, and the issuer's key is in
`CASEFREEZE_ISSUER_KEY`.

```sh
casefreeze setup --asset DEMO --officers G...,G...,G... --reviewer G... --wasm casefreeze.wasm \
    --emergency-window 72h --cooldown 168h --answer-time 336h --yes
```

**1. Two officers freeze the holder.** They give a reason and attach an order. The documents stay with the issuer; only
their fingerprints go on the network. While the trustline stays frozen, the holder cannot send the tokens in it. That
does not cover every route: see [what a freeze does not stop](#what-a-freeze-does-not-stop).

```sh
casefreeze freeze --contract C... --holder G... --reason reason.txt --order order.txt
```

This needs `CASEFREEZE_OFFICER_KEY`, `CASEFREEZE_SECOND_KEY` and `CASEFREEZE_ISSUER_KEY`. Officers on two computers
use [`prepare`, `approve` and `submit`](https://github.com/casefreeze/kit#two-officers-two-computers) instead.

**2. The holder looks up the case, and appeals.** `status` needs only the token and the holder's address. It finds the
contract and the case, and says what the holder can do. The reason itself is in the issuer's document: the network has
only its fingerprint, so the holder asks the issuer for it. `appeal` is signed with the holder's own key, in
`CASEFREEZE_HOLDER_KEY`.

```sh
casefreeze status --asset DEMO:G... --holder G...
casefreeze appeal --contract C... --case N --appeal appeal.txt
```

**3. The reviewer answers**, with `CASEFREEZE_REVIEWER_KEY`. `--reject` says the freeze was wrong: the case closes and
the holder can send again. `--uphold` says it was right. A reviewer cannot lift a court order.

```sh
casefreeze decide --contract C... --case N --holder G... --decision answer.txt --reject
```

**4. Anyone can check it.** The [record](https://github.com/casefreeze/record) reads the cases from the network, with
no key, and writes [a page](https://casefreeze.github.io/record/case/2/) showing each step and when it happened.

If the reviewer does not answer in time, anyone can release the holder with `casefreeze release-late`, unless the
order is from a court. Nobody but
the people holding the documents can read them. See
[docs/LIMITATIONS.md](docs/LIMITATIONS.md).

## Proven on testnet (2 January 2027)

Contract:
[`CDPG5LB6…GGUG`](https://stellar.expert/explorer/testnet/contract/CDPG5LB6MJVUW6WBODQES3LDUORKDRGGIBOT6M34QLN6BKDIUWRNGGUG).
Full log: [`testnet-run.log`](testnet-run.log). Testnet resets will remove the contract.

| What happened | Result |
|---|---|
| A stranger tries to freeze | refused |
| One officer freezes, the holder tries to send | refused |
| The holder appeals that freeze, the reviewer tries to uphold it with no order | refused |
| Nobody confirms within 90 seconds | anyone lifted the freeze |
| The same officer tries to freeze again straight away | refused |
| Two officers freeze, the holder appeals, the reviewer accepts | the holder could send again |
| Freezing that holder again after they won | refused |
| Opening a second case on a holder, not from a court | refused |
| Court order: the reviewer disagrees | the freeze stayed |
| One officer tries to release it, then two | refused, then released |
| The issuer fully revokes a frozen holder | the offer they had standing was gone |
| The reviewer refuses the appeal | the holder still could not send, until two officers released them |
| The issuer stops a frozen holder for its own reason and records a hold, then two officers release the case | the holder still could not send; after 90 seconds anyone lifted the hold, and the holder could |
| An officer tries to record a hold, someone lifts it early, the power is handed back while it is pending | all refused |
| The issuer unfreezes with its own key | the contract reported the bypass |
| A frozen holder deletes the empty trustline and adds it back (frozen without the kit, so nothing was left on the line) | allowed again, until an officer applied the case again |
| One of three officers loses the key | the other two closed the case, and with the reviewer handed the power back |
| The reviewer does not answer an appeal in 100 seconds | upholding it was refused, and anyone released the holder |
| Freezing that holder again straight away | refused |
| Handing the power back while a case is open, then with none | refused, then the issuer was the admin again |
| Handing the power to an account that did not issue the token | refused |
| The issuer sets up a new contract with other officers | a new officer could freeze, one who was left out could not act, and the old cases could still be read |
| Reading the cases | every one counted; closed ones say how they ended |

## What a freeze does not stop

A case records who froze an account and why, and applies the issuer's authorization to that account. **It is not a
guarantee that a holder cannot move tokens by any route.** What is and is not promised is on
[one page](docs/GUARANTEES.md).

- A freeze made through Stellar's asset contract leaves the holder's **existing sell offers open**. In the test, 10
  tokens sold from a frozen account. A second step by the issuer (a full revoke) removed the offer, and the case could
  still be released afterwards. The kit's `freeze` does both.
- A frozen holder with no balance can **delete the trustline and add it back**, and the new one is not frozen if the
  issuer does not require approval for new trustlines. The contract lets an officer apply the case again, which does
  not undo anything done in between.
- The kit now stops the delete: its full revoke leaves 0.0000001 of the token on an empty line. A holder who acts
  before that transaction, or who deleted the line before the freeze, is not stopped, and v0.1.0 does not do it.
- So **tokens placed elsewhere before the freeze can still move**. On testnet, before the kit did that, a holder under
  an open and fully revoked case sent on 100 tokens from a claimable balance made before the freeze, in
  [one transaction](https://stellar.expert/explorer/testnet/tx/9ba601007ad93a0d7b539be654a25839c4e3a6893d2757b7db6d8cadfedc1215)
  that removed the trustline, added it back, claimed and paid. The record does not show this kind of movement.
- With an issuer that **approves new trustlines by hand**, the same transaction was refused. That setting does not
  cover a second claimant, and the contract does not enforce it:
  [the test report](docs/TRUSTLINE_ESCAPE.md).
- Tokens the holder put in a **liquidity pool** can still be bought after the contract's freeze. The issuer's full
  revoke takes the holder out of the pool. [The test](docs/LIQUIDITY_POOLS.md).
- **Closing the last case authorizes the account again**, even if the issuer stopped it with its own key for a separate
  reason while the case was open: the contract cannot tell the two apart. An issuer that records a **hold** keeps the
  account stopped past the close, for as long as an emergency freeze lasts ([the limits](docs/LIMITATIONS.md)).

See [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

[What a freeze on Stellar does, and does not do](docs/FREEZES.md) gives the whole picture, for people who have never
used CaseFreeze.

## How long a case stays stored

Each change to a case stores it for 90 days. After that it is **archived, not lost**: Stellar restores it in the next
transaction that uses it. From day 30 anyone can renew a case with `keep_alive`; nothing does it by itself.
[The limits](docs/LIMITATIONS.md).

## Three repositories

| Repository | What it is | State |
|---|---|---|
| [contracts](https://github.com/casefreeze/contracts) | the case rules (Rust) | works on testnet |
| [kit](https://github.com/casefreeze/kit) | Go command line and watcher for issuers and holders | `setup`, `freeze`, `revoke`, `confirm`, `release`, `decide`, `status`, `appeal`, `release-late`, `prepare-hand-back` and `watch` work on testnet |
| [record](https://github.com/casefreeze/record) | public page showing the cases of one CaseFreeze contract | reads them from testnet; [example cases are online](https://casefreeze.github.io/record/) |

## Documents

[What is guaranteed](docs/GUARANTEES.md) · [What a freeze does](docs/FREEZES.md) · [Trustline test](docs/TRUSTLINE_ESCAPE.md) · [Pool test](docs/LIQUIDITY_POOLS.md) · [Product](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) ·
[Essentials](docs/ARCHITECTURE_ESSENTIALS.md) · [Structure](docs/project_structure.md) ·
[Limitations](docs/LIMITATIONS.md) · [Roadmap](ROADMAP.md) · [Planned issues](docs/ISSUE_PLAN.md) ·
[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Run it

Needs Rust, the Stellar CLI and WSL or Linux.

```bash
bash scripts/test.sh          # unit tests
bash scripts/testnet.sh       # the whole story on testnet with throwaway keys
bash scripts/freeze-facts.sh  # what a freeze stops and leaves alone, on testnet
bash scripts/trustline-escape.sh  # deleting and re-adding a frozen trustline, under both kinds of issuer
bash scripts/break-check.sh   # breaks the rules one at a time and expects the tests to notice each
```
