# CaseFreeze

**Due process for freezing tokens on Stellar.** Testnet only. Not audited.

**[Try it yourself in your browser](https://casefreeze.github.io/record/try/):** be the holder, get frozen, appeal.

[See example cases on the public record](https://casefreeze.github.io/record/) ·
[Follow one case, start to finish](#one-case-start-to-finish)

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
- **An appeal.** The holder files it, and a named reviewer answers it. The reviewer cannot uphold a freeze before
  there is an order, and from then has a set time, after which anyone can release the holder. A court order stays with
  the court. A holder who wins cannot simply be frozen again: for a set time that takes a court order.
- **Taking tokens back** needs two officers, an order and a notice period, and waits for an unanswered appeal
  unless the order is from a court.
- **A way out.** The issuer gets the power back with two officers and the reviewer, once no case is open.
- **Officers can change.** Two of them, the reviewer and everyone who joins sign. Open cases carry on.
- **A public record** of every case, and of what the issuer does around the rules with its own key: freezing with no
  case, letting a frozen account go, or taking tokens back.

```mermaid
stateDiagram-v2
    [*] --> Emergency: one officer freezes
    [*] --> Ordered: two officers freeze with an order
    Emergency --> Ordered: second officer attaches the order
    Emergency --> Closed: withdrawn, or time runs out
    Ordered --> Closed: two officers release
    Ordered --> Closed: reviewer accepts an appeal, or does not answer in time (not a court order)
```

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

**Once, before any freeze: the issuer sets the token up**, naming two or more officers, a reviewer for appeals and the
time limits. `casefreeze.wasm` is this repository built with `stellar contract build`, and the issuer's key is in
`CASEFREEZE_ISSUER_KEY`.

```sh
casefreeze setup --asset DEMO --officers G...,G... --reviewer G... --wasm casefreeze.wasm \
    --emergency-window 72h --cooldown 168h --notice 24h --answer-time 336h --yes
```

**1. Two officers freeze the holder.** They give a reason and attach an order. The documents stay with the issuer; only
their fingerprints go on the network. From now on the holder cannot send the token.

```sh
casefreeze freeze --contract C... --holder G... --reason reason.txt --order order.txt
```

This needs `CASEFREEZE_OFFICER_KEY`, `CASEFREEZE_SECOND_KEY` and `CASEFREEZE_ISSUER_KEY`. Officers on two computers
use [`prepare`, `approve` and `submit`](https://github.com/casefreeze/kit#two-officers-two-computers) instead.

**2. The holder appeals**, signing with their own key. The kit has no command for this yet, so it is the
[Stellar CLI](https://developers.stellar.org/docs/tools/cli), where `holder` is the holder's identity. `sha256sum`
prints the fingerprint of the holder's document: the 64 characters before the file name.

```sh
sha256sum appeal.txt
stellar contract invoke --id C... --source holder --network testnet --send=yes -- appeal --case_id N --appeal FINGERPRINT
```

**3. The reviewer answers**, with `CASEFREEZE_REVIEWER_KEY`. `--reject` says the freeze was wrong: the case closes and
the holder can send again. `--uphold` says it was right. A reviewer cannot lift a court order.

```sh
casefreeze decide --contract C... --case N --holder G... --decision answer.txt --reject
```

**4. Anyone can check it.** The [record](https://github.com/casefreeze/record) reads the cases from the network, with
no key, and writes [a page](https://casefreeze.github.io/record/case/2/) showing each step and when it happened.

If the reviewer does not answer in time, anyone can release the holder, unless the order is from a court. Nobody but
the people holding the documents can read them. See
[docs/LIMITATIONS.md](docs/LIMITATIONS.md).

## Proven on testnet (27 December 2026)

Contract:
[`CD5ERAQW…BCVV`](https://stellar.expert/explorer/testnet/contract/CD5ERAQWZEAG5KGO5HF7VXKR6J52GINUSMBPGB2FFLGGBQ6H2LH2BCVV).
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
| Taking tokens back before the notice period ends | refused |
| Taking them while the appeal has no answer | refused |
| The reviewer refuses the appeal, two officers take 10 tokens | taken |
| Taking the whole balance while 50 are on sale | refused until a full revoke removed the offer |
| The issuer unfreezes with its own key | the contract reported the bypass |
| A frozen holder deletes the empty trustline and adds it back | allowed again, until an officer applied the case again |
| An officer loses the key while a case is open | the other two and the reviewer removed that officer, and closed the case |
| The reviewer does not answer an appeal in 150 seconds | upholding it was refused, and anyone released the holder |
| Freezing that holder again straight away | refused |
| Handing the power back while a case is open, then with none | refused, then the issuer was the admin again |
| Reading the cases | every one counted; closed ones say how they ended |

## Two things worth knowing about Stellar freezes

A freeze made through Stellar's asset contract leaves the holder's **existing sell offers open**. In the test, 10
tokens sold from a frozen account. A second step by the issuer (a full revoke) removed the offer, and the case could
still be released afterwards. The kit's `freeze` does both.

A frozen holder with no balance can also **delete the trustline and add it back**, and the new one is not frozen.
The contract lets an officer apply the case again, and reports the holder as going around it until then. See
[docs/LIMITATIONS.md](docs/LIMITATIONS.md).

[What a freeze on Stellar does, and does not do](docs/FREEZES.md) gives the whole picture, for people who have never
used CaseFreeze.

## Three repositories

| Repository | What it is | State |
|---|---|---|
| [contracts](https://github.com/casefreeze/contracts) | the case rules (Rust) | works on testnet |
| [kit](https://github.com/casefreeze/kit) | Go command line and watcher for issuers and holders | `setup`, `freeze`, `revoke`, `confirm`, `release`, `decide`, `clawback`, `watch` and officer changes work on testnet |
| [record](https://github.com/casefreeze/record) | public page showing every case and its state | reads every case on testnet; [example cases are online](https://casefreeze.github.io/record/) |

## Documents

[What a freeze does](docs/FREEZES.md) · [Product](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) ·
[Essentials](docs/ARCHITECTURE_ESSENTIALS.md) · [Structure](docs/project_structure.md) ·
[Limitations](docs/LIMITATIONS.md) · [Roadmap](ROADMAP.md) · [Planned issues](docs/ISSUE_PLAN.md) ·
[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Run it

Needs Rust, the Stellar CLI and WSL or Linux.

```bash
bash scripts/test.sh          # unit tests
bash scripts/testnet.sh       # the whole story on testnet with throwaway keys
bash scripts/freeze-facts.sh  # what a freeze stops and leaves alone, on testnet
bash scripts/break-check.sh   # breaks the rules one at a time and expects the tests to notice each
```
