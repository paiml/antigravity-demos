# Antigravity demos

A small Rust command-line tool, and demos that work on it with Google Antigravity.

The tool is a training log. It records sets, shows progress and personal bests, and keeps
everything in one local file: no server, no account, no network. The training data here is
invented. The tool records and adds up; it gives no training or health advice.

## Run the checks

You need Rust, [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov),
[`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny)
and [`pv`](https://github.com/paiml/aprender).

```text
make gate
```

It runs the format check and Clippy, the tests with 100% line coverage, every contract in
[`contracts/`](contracts) with the tests it names, and the supply-chain policy.

## License

MIT
