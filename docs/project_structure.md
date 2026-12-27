# Project structure

One organisation, `casefreeze`, with three repositories.

```text
contracts/                    this repository
  contracts/freeze/src/       lib.rs (the calls), cases.rs (storage and who may act), types.rs
  contracts/test-holder/      a contract that holds tokens, for tests only
  contracts/test-wallet/      a smart wallet that checks its owner's signature, for tests only
  contracts/freeze/src/test/  mod.rs (setup), appeals.rs, contracts.rs, wallets.rs, handback.rs, limits.rs, records.rs,
                              refreeze.rs, rotate.rs, rules.rs, signatures.rs, take.rs
  scripts/                    test.sh, testnet.sh, freeze-facts.sh, break-check.sh, check_roadmap.py
  .github/                    CI, issue and pull request templates
  docs/
kit/
  cmd/casefreeze/             the command line
  contract/                   data shapes and calls
  trustline/                  full revoke and flag reading
  watch/                      what needs attention
record/
  main.go                     reads one deployment and writes its pages
  internal/read/              every case and the rules, from the chain
  internal/page/              the list, one page a case, their look
```
