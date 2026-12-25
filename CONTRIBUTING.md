# Contributing

Thanks for helping.

## What you need

- Rust with the `wasm32v1-none` target
- [stellar-cli](https://developers.stellar.org/docs/tools/cli)
- Linux or WSL for the scripts

## Checks

```sh
cd contracts/freeze
cargo fmt -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
stellar contract build
```

CI runs the same things on every pull request.

## Sending a change

- For anything bigger than a small fix, open an issue first so we can agree on the approach.
- Keep a pull request to one thing.
- Update [ROADMAP.md](ROADMAP.md) in the same pull request. If your change touches no item, put
  `Roadmap: none - <reason>` on a line of its own in a commit message. CI checks this.
- A bug fix comes with a test that fails without the fix.
- Say how you checked it, and say what you could not check.
- Use plain language in anything a holder or an issuer will read.

## Things we're strict about

- **No secret keys** in code, tests, logs or pull requests.
- **No personal data or document text** on chain or in the repository. Only fingerprints.
- **Testnet only.**

## Security problems

See [SECURITY.md](SECURITY.md).
