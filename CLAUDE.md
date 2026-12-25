# Working rules

Read `AGENTS.md` and `docs/ARCHITECTURE_ESSENTIALS.md` first.

- Every change updates `ROADMAP.md`, or the commit message has a line `Roadmap: none - <reason>`.
- Testnet only. No mainnet, nothing that costs money, no release or publish without the owner's yes.
- No names, document text or secrets on-chain or in the repository.
- Claim only what was actually run. Say which things are unit tested and which ran on testnet.
- Show that a new test can fail. For a new rule, add it to `scripts/break-check.sh`.
- Run `bash scripts/test.sh` before finishing. Do not run two builds at once.
- Do not build beyond the roadmap without saying why.
