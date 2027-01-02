# Roadmap: contracts

`[x]` done and checked, `[~]` partly, `[ ]` not started. **Update this file with every change.**
The kit and record repositories have their own.

## Phase 0: Proof and setup

- [x] 0.1 Case rules with unit tests
- [x] 0.2 Whole story run on testnet
- [x] 0.3 Product, architecture and issue documents
- [x] 0.4 Name picked (CaseFreeze); three public repositories (25 December 2026)
- [x] 0.5 Licence, security policy, contributing guide, issue and PR templates
- [x] 0.6 CI: format, lint, tests, roadmap check (first run passed 25 December 2026)
- [x] 0.7 Contract split into modules, folders for all three repositories

## Phase 1: Close the holes in the rules

- [x] 1.1 One officer cannot repeat a freeze to get around the time limit
- [x] 1.2 Two-officer release and a refused appeal run on testnet
- [x] 1.3 Removing and re-adding the trustline: a case can still close; `refreeze` applies it again
- [x] 1.4, 1.5 Taking tokens back under an ordered case: built, and **taken out on 27 December 2026**. CaseFreeze is
      about freezing fairly. Taking tokens is a larger power that cannot be undone, and the rules do not need it
- [x] 1.6 Admin role can be handed back (26 December 2026). Replacing officers inside a contract was built too, and
      **taken out on 27 December 2026**: handing back and setting up a new contract does the same, with less to trust
- [~] 1.12 Replace a reviewer who lost the key or left: a spare key on the reviewer's account covers a lost key or a
      handover (26 December 2026). Replacing a reviewer who will not act is not built
- [x] 1.7 Keep case storage alive (90 days from a change; anyone can renew)
- [x] 1.8 Case dates, how it ended, and a count so every case can be read
- [x] 1.9 The reviewer cannot release a court order
- [~] 1.10 Test contract accounts and liquidity pool holders: a holder that is a contract, in unit tests and on testnet
      (26 December 2026). A smart wallet, signed for by its owner, can appeal (27 December 2026, a test wallet). A
      passkey wallet and liquidity pools are not tested
- [x] 1.11 Anyone can read the setup with `config`, for the kit and the record
- [x] 1.13 A won appeal cannot be undone by opening another case: one open case that is not from a court, and then
      only a court order until the cooldown has passed (unit tests and testnet, 27 December 2026)
- [x] 1.14 The reviewer has a time to answer an appeal; after it anyone can release the holder, court orders excepted
      (unit tests and testnet, 27 December 2026)
- [x] 1.15 The reviewer cannot uphold a freeze before there is an order, and their time starts once there is both.
      A holder who appealed early could have that one appeal refused before seeing any order (unit tests,
      27 December 2026)

## Phase 4: Show and check

- [~] 4.1 One-command demo and a short video: `scripts/demo.sh` in the kit shows a freeze, an appeal and the holder
      being freed on testnet (27 December 2026). The video is not made
- [ ] 4.2 Independent security review of the contract
- [x] 4.3 Write up what a freeze on Stellar does and does not do: [docs/FREEZES.md](docs/FREEZES.md), with
      `scripts/freeze-facts.sh` to check it on testnet (27 December 2026)
- [x] 4.4 Say what a freeze does not stop, after a testnet run in which tokens moved while a case was open
      (28 December 2026)
- [x] 4.5 Say no more than was checked: what a freeze stops, and what `watch` and the record can see (28 December
      2026)
- [x] 4.6 Run the delete-and-add-back route again under both kinds of issuer, with what approval by hand does not
      cover (testnet, 1 January 2027): [docs/TRUSTLINE_ESCAPE.md](docs/TRUSTLINE_ESCAPE.md)
- [x] 4.7 Write what the contract guarantees and who does what: [docs/GUARANTEES.md](docs/GUARANTEES.md). Requiring
      approval was found to shut out new contract holders (testnet, 1 January 2027)
- [x] 4.8 Stop a frozen holder deleting an empty line: the kit's full revoke leaves 0.0000001 on it (kit roadmap 2.19;
      testnet, 1 January 2027). The contract is unchanged, because a holder could block the payment there
- [x] 4.9 Check the case rules against their tests by breaking them one at a time. Four breaks went unnoticed, two of
      which would allow a second ordinary case on one holder. The contract was right; tests and break checks were added
      (1 January 2027)
- [x] 4.10 `hand_back` gives the admin role only to the account that issued the token, because a wrong address could
      never be undone (unit tests and testnet, 1 January 2027)
- [x] 4.11 Test what happens as a case's storage runs out, and write down the limits: renewing early does nothing, an
      archived case reads the same and is still in force, and anyone can bring it back (unit tests in the Soroban test
      environment, 1 January 2027; no case has been archived on a real network)
- [x] 4.12 Run on testnet what a freeze does to a holder with tokens in a liquidity pool. The contract's freeze alone
      leaves them for sale; the full revoke takes the holder out of the pool
      ([docs/LIQUIDITY_POOLS.md](docs/LIQUIDITY_POOLS.md), 1 January 2027)

- [x] 4.13 The issuer can hold a holder it has also stopped itself, so closing the last case leaves them stopped for
      as long as an emergency freeze lasts (unit tests and testnet, 2 January 2027)

(Phases 2 and 3 are the kit and the record.)

## Next

Planned, not started. Details are in the [planned issues](docs/ISSUE_PLAN.md).

- [ ] An independent security review of the contract (4.2)
