# Contributing

Every contribution helps, including a typo fix, a bug report, or a question about how something works. You don't need to be an AHE student to help. For anything bigger than a small fix, opening an issue first is a good idea, so we can agree on the approach before you spend time on it.

## Setup

```bash
git clone https://github.com/wielorzeczownik/ahe-ics.git
cd ahe-ics
cp .env.example .env          # set AHE_USERNAME and AHE_PASSWORD
cargo run --bin ahe-ics
```

For the shared variant, copy `.env.shared.example` instead and run `cargo run --bin ahe-ics-shared`.

`Dockerfile` and `Dockerfile.alpine` don't compile anything. They package a Linux binary that is already built, the same way the release does. To build an image locally, build the binary first and put it in `docker-context/<platform>/`:

```bash
cargo zigbuild --release --locked --target x86_64-unknown-linux-gnu.2.35 --bin ahe-ics
mkdir -p docker-context/linux/amd64
cp target/x86_64-unknown-linux-gnu/release/ahe-ics docker-context/linux/amd64/
docker build --platform linux/amd64 -t ahe-ics .
```

For the shared variant, build `ahe-ics-shared` and pass `--build-arg BIN=ahe-ics-shared`. For `Dockerfile.alpine`, use the `x86_64-unknown-linux-musl` target.

## Checks

CI runs these on every pull request. You don't have to run them all locally, since CI will point out anything that's off:

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked

hadolint Dockerfile Dockerfile.alpine
shfmt --diff scripts/
shellcheck scripts/*.sh
jactionlint
markdownlint-cli2 "**/*.md"
npx prettier --check .
```

Without the tools installed, run them in Docker, e.g.:

```bash
docker run --rm -v "$(pwd):/src" -w /src hadolint/hadolint hadolint Dockerfile
docker run --rm -v "$(pwd):/workdir" davidanson/markdownlint-cli2 "**/*.md"
```

## Tests

Tests sit next to the code they cover, in a `#[cfg(test)] mod tests` in the same file.

## Commits and pull requests

Commits follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat: ...`, `fix: ...`), because the changelog and version bumps are generated from them. Don't worry if you get the prefix wrong, it can be fixed before merging.

Smaller PRs that do one thing are easier to review. Tests for behavior changes are very welcome. If you're not sure how to test something, open the PR anyway and we'll work it out together.

Bugs and ideas go to [issues](https://github.com/wielorzeczownik/ahe-ics/issues). Security problems go through [SECURITY.md](SECURITY.md).

Contributions are licensed under the [MIT License](LICENSE).
