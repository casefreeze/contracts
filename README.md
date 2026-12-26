# CaseFreeze

**Due process for freezing tokens on Stellar.** Testnet only. Not audited.

## The problem

An issuer of a regulated token on Stellar can stop a holder from moving their money with one signed transaction.
The network records that it happened. It does not record why, who else agreed, when it ends, or how the holder can
object. A holder frozen by mistake can only send an email and wait.

## What this proposes

The issuer hands the freeze power to a contract. From then on, a freeze made through it is a **case**:

- **A reason**, stored as a fingerprint of the issuer's document.
- **Two people.** One officer can freeze at once in an emergency. A second must attach an order to keep it.
- **An end.** An emergency freeze that nobody confirms can be lifted by anyone after a time limit, and one officer
  cannot simply freeze again.
- **An appeal.** The holder files it, a named reviewer answers it. A court order stays with the court.
- **Taking tokens back** needs two officers, an order and a notice period, and waits for an unanswered appeal
  unless the order is from a court.
- **A way out.** The issuer gets the power back with two officers and the reviewer, once no case is open.
- **Officers can change.** Two of them, the reviewer and everyone who joins sign. Open cases carry on.
- **A public record**, including whether the issuer went around the contract with its own key.

```mermaid
stateDiagram-v2
    [*] --> Emergency: one officer freezes
    [*] --> Ordered: two officers freeze with an order
    Emergency --> Ordered: second officer attaches the order
    Emergency --> Closed: withdrawn, or time runs out
    Ordered --> Closed: two officers release
    Ordered --> Closed: reviewer accepts an appeal (not a court order)
```

## Proven on testnet (26 December 2026)

Contract:
[`CC2ZBIT6…7YOD`](https://stellar.expert/explorer/testnet/contract/CC2ZBIT6H7DSEZAWH535DASC5TDIA7BS2U7CYON2A5IHF47L5WNE7YOD).
Full log: [`testnet-run.log`](testnet-run.log). Testnet resets will remove the contract.

| What happened | Result |
|---|---|
| A stranger tries to freeze | refused |
| One officer freezes, the holder tries to send | refused |
| Nobody confirms within 90 seconds | anyone lifted the freeze |
| The same officer tries to freeze again straight away | refused |
| Two officers freeze, the holder appeals, the reviewer accepts | the holder could send again |
| Court order: the reviewer disagrees | the freeze stayed |
| One officer tries to release it, then two | refused, then released |
| Taking tokens back before the notice period ends | refused |
| Taking them while the appeal has no answer | refused |
| The reviewer refuses the appeal, two officers take 10 tokens | taken |
| Taking the whole balance while 50 are on sale | refused until a full revoke removed the offer |
| The issuer unfreezes with its own key | the contract reported the bypass |
| A frozen holder deletes the empty trustline and adds it back | allowed again, until an officer applied the case again |
| An officer loses the key while a case is open | the other two and the reviewer removed that officer, and closed the case |
| Handing the power back while a case is open, then with none | refused, then the issuer was the admin again |
| Reading the cases | seven counted; closed ones say how they ended |

## Two things worth knowing about Stellar freezes

A freeze made through Stellar's asset contract leaves the holder's **existing sell offers open**. In the test, 10
tokens sold from a frozen account. A second step by the issuer (a full revoke) removed the offer, and the case could
still be released afterwards. The kit's `freeze` does both.

A frozen holder with no balance can also **delete the trustline and add it back**, and the new one is not frozen.
The contract lets an officer apply the case again, and reports the holder as going around it until then. See
[docs/LIMITATIONS.md](docs/LIMITATIONS.md).

## Three repositories

| Repository | What it is | State |
|---|---|---|
| [contracts](https://github.com/casefreeze/contracts) | the case rules (Rust) | works on testnet |
| [kit](https://github.com/casefreeze/kit) | Go command line and watcher for issuers and holders | `setup`, `freeze`, `revoke`, `confirm`, `release`, `decide`, `clawback`, `watch` and officer changes work on testnet |
| [record](https://github.com/casefreeze/record) | public page showing every case and its state | reads every case on testnet; [example cases are online](https://casefreeze.github.io/record/) |

## Documents

[Product](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) ·
[Essentials](docs/ARCHITECTURE_ESSENTIALS.md) · [Structure](docs/project_structure.md) ·
[Limitations](docs/LIMITATIONS.md) · [Roadmap](ROADMAP.md) · [Planned issues](docs/ISSUE_PLAN.md) ·
[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Run it

Needs Rust, the Stellar CLI and WSL or Linux.

```bash
bash scripts/test.sh          # unit tests
bash scripts/testnet.sh       # the whole story on testnet with throwaway keys
bash scripts/break-check.sh   # breaks sixteen rules, one at a time, and expects the tests to notice each
```
