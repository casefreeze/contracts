# Project structure

One organisation, `casefreeze`, with three repositories.

```text
contracts/                    this repository
  contracts/freeze/src/       lib.rs (the calls), cases.rs (storage and who may act), holds.rs (the issuer's hold), asset.rs, types.rs
  contracts/test-holder/      a contract that holds tokens, for tests only
  contracts/test-wallet/      a smart wallet that checks its owner's signature, for tests only
  contracts/freeze/src/test/  mod.rs (setup), appeals.rs, contracts.rs, wallets.rs, handback.rs, holds.rs, limits.rs, records.rs,
                              refreeze.rs, rules.rs, signatures.rs
  scripts/                    test.sh, testnet.sh, freeze-facts.sh, break-check.sh, check_roadmap.py
  .github/                    CI, issue and pull request templates
  docs/
kit/
  cmd/casefreeze/             the command line
  setup/                      puts a new deployment in place
  freeze/                     a complete freeze: the case, then the issuer's full revoke
  casework/                   what can be done to a case after it is opened, and what a holder can do
  watch/                      what needs attention
  contract/                   data shapes and calls
  chain/                      reads and changes a deployment through Stellar RPC, and requests signed by several people
  account/                    which keys can sign for an account
  trustline/                  how far a holder may use the token
  history/                    what was done to a token, as the network logged it
  internal/fakerpc/           a stand-in for the network, for tests only
  scripts/                    the demo, and one script for each story run on testnet
record/
  main.go                     reads one deployment and writes its pages
  cmd/try/                    the page where a visitor is the holder, built for the browser
  internal/read/              every case and the rules, from the chain
  internal/outside/           what was done around the rules, kept from one reading to the next
  internal/page/              the list, one page a case, their look
  internal/tryit/             the story behind the try page
```
