# Planned issues

**None of these are created yet.** Each is small and does not wait for another in the list. The design work in
Phase 1 (roadmap 1.5, 1.6, 1.8) is the maintainer's. Before issues open in a phase, the maintainer adds the
empty modules they need.

## Phase 0 (no issues: maintainer setup)

## Phase 1: rules (6)

| Title | Steps | Done when |
|---|---|---|
| Testnet check: a trustline made before clawback was switched on | script it, write what happens | a dated note in `docs/` |
| Unit test: confirm twice is refused | one test | it fails if the check is removed |
| Unit test: actions on a closed case are refused | one test for appeal and confirm | both return `CaseClosed` |
| Unit test: unknown case number | one test | returns `NoSuchCase` |
| Testnet check: a re-created trustline when the issuer requires authorization | script it, write what happens | a dated note in `docs/` |
| Testnet check: a holder with tokens in a liquidity pool | freeze and claw back, write what happens | a dated note in `docs/` |

## Phase 2: kit (6)

| Title | Steps | Done when |
|---|---|---|
| `verify` command: check a document against a case | one command and tests | says match or no match for the reason, order, appeal or decision |
| `config` command: who the officers and reviewer are, and the time limits | print what the `config` call returns | example output in README |
| Take the contract address and RPC server from the environment | read `CASEFREEZE_CONTRACT` and `CASEFREEZE_RPC` | a test shows a flag wins over the variable |
| `status` command | print open cases and flags | example output in README |
| `appeal` command | wrap the appeal call | test against a mocked client |
| Example: a wallet explains a failed send | short script | runs against testnet |

## Phase 3: record (5)

| Title | Steps | Done when |
|---|---|---|
| Case state badge | a small label for emergency, ordered, closed | a test for each state |
| Time-left display | how long an unconfirmed freeze had left when the page was made | tested at zero and past |
| Bypass warning banner | read `bypassed` for each open case and show it | screenshot in the PR |
| Empty list and stale page | say so when there are no cases, or when the page is over a day old | both visible in tests |
| Keyboard and screen reader pass on the case page | fix what the check finds | no serious findings |

## Phase 4: show (2)

| Title | Steps | Done when |
|---|---|---|
| Glossary for non-lawyers | freeze, revoke, clawback, order | linked from README |
| Walkthrough for a holder | how to check and appeal | follows the real commands |

Total: 19.
