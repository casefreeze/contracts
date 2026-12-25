# Project structure

One organisation, `casefreeze`, with three repositories.

```text
contracts/                    this repository
  contracts/freeze/src/       lib.rs (the calls), cases.rs (storage and who may act), types.rs
  contracts/freeze/src/test/  mod.rs (setup), rules.rs, limits.rs
  scripts/                    test.sh, testnet.sh, break-check.sh, check_roadmap.py
  .github/                    CI, issue and pull request templates
  docs/
kit/
  src/client/                 contract calls and data shapes
  src/trustline/              full revoke and flag reading
  src/cli/                    freeze, confirm, appeal, decide, status
  test/  examples/
record/
  src/pages/                  asset overview, one case
  src/data/                   what the pages show
  test/
```
