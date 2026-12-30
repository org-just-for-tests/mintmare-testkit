# Mintmare

Read BUILD.md in the mintmare repository before doing anything. It is the source of truth for all three repositories. If a decision changes, edit BUILD.md first.

## Commands
mintmare, in runner/:  pnpm lint | pnpm typecheck | pnpm test
mintmare-contracts:    cargo fmt --check | cargo clippy --all-targets -- -D warnings | cargo test | stellar contract build
mintmare-testkit:      cargo fmt --check | cargo clippy --all-targets -- -D warnings | cargo test

## Rules
- Work on one milestone at a time and stop at its gate.
- Testnet and local only. Never add a mainnet option.
- Never print, log or commit a secret key.
- Set issuer flags before creating trustlines or balances. One issuer per behaviour.
- Never set AUTH_IMMUTABLE.
- A network problem is ERROR, never FAIL.
- Every FAIL shows the numbers that prove it.
- Do not open issues or pull requests on other repositories.
- Do not trust memory for soroban-sdk or stellar-sdk functions. Check the installed version.

## Git
- Small commits, one concern each, in plain words.
- Commit and push only when asked.
- Never add an AI as author, co-author or contributor. No "Co-Authored-By" line for an AI and no "Generated with" footer, in commits or pull requests.
- Never backdate commits.
