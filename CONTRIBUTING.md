# Contributing

Solo hobby project. PRs welcome for personal use forks.

```powershell
cd rust\app
cargo build
cargo test
cargo clippy
```

- Never commit `config.json`, `.env`, keys, models, `target/`
- Add tests for new config/ai/sprite behavior (`cargo test` in `rust/app`)
- Keep ru/uk/en translations in sync (the `i18n_keys_match` test enforces it)

