# Contributing to dtn7-rs

## Setup

Besides a stable Rust toolchain, development uses:

- [just](https://github.com/casey/just) to run common tasks,
- [prek](https://github.com/j178/prek) to run formatters and linters as Git hooks,
- optionally [uv](https://github.com/astral-sh/uv) for `just lint`, and a nightly toolchain with [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) for `just fuzz`.

Install the required tools and set up the Git hooks:

```sh
cargo install --locked just prek
prek install
```

The Git hooks run formatting checks, clippy, rustdoc, typo checks, and TOML/YAML validation before each commit.
Before each push, they run the tests.

For `just update`, install [cargo-edit](https://github.com/killercup/cargo-edit) and [Pinprick](https://github.com/starhaven-io/pinprick) with `cargo install --locked cargo-edit pinprick`.
Pinprick needs `GITHUB_TOKEN` or a signed-in GitHub CLI (`gh auth login`).

## Common tasks

Run `just` to list all recipes.
The most important ones:

| Recipe                  | Purpose                                                                                                       |
| ----------------------- | ------------------------------------------------------------------------------------------------------------- |
| `just fix`              | Apply clippy and rustfmt fixes in place.                                                                      |
| `just lint`             | Check formatting, clippy and rustdoc without changing files.                                                  |
| `just check`            | Type-check all targets.                                                                                       |
| `just test`             | Run the unit, integration and doc tests.                                                                      |
| `just test-integration` | Run the shell-based tests in `tests/`, which start local `dtnd` instances. They need `curl`, `jq` and `perl`. |
| `just fuzz [seconds]`   | Run every fuzz target for the given time (default 30 s).                                                      |
| `just prek`             | Run all prek hooks on all files.                                                                              |
| `just update`           | Update Cargo dependencies, prek hooks and pinned GitHub Actions.                                              |

Run `just update` or run its steps separately with `just update-cargo`, `just update-prek` and `just update-actions`.
The Cargo step runs `cargo upgrade` and `cargo update` for each workspace, leaving incompatible upgrades for separate review.
Review the diff, then run `just lint` and `just test`.

The fuzz targets in `fuzz/` are a separate Cargo workspace, so a plain `cargo` command at the root skips them.
The `check`, `clippy`, `fmt` and `update-cargo` recipes cover both workspaces.

CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) runs the same recipes for every pull request and every push to `master`.
It also checks that the workspace builds with the oldest supported Rust version, the `rust-version` in the workspace `Cargo.toml`.
When a change needs a newer Rust version, raise `rust-version`, and the Rust version in `dockerfiles/` if it is older.

## Commit messages

Commits follow [Conventional Commits](https://www.conventionalcommits.org/), e.g. `fix(tcpcl): ...` or `feat!: ...`.
The changelog is generated from them with [git-cliff](https://git-cliff.org/).

## Releases

Maintainers release with `./release.sh vX.Y.Z`, which updates the versions and the changelog, then commits and tags the release.
Pushing the tag starts [`.github/workflows/cd.yml`](.github/workflows/cd.yml), which creates the GitHub release with binaries for Linux and macOS and publishes the crate to crates.io.
Pushing the tag also starts [`.github/workflows/container.yml`](.github/workflows/container.yml), which publishes the container images to Docker Hub and GHCR.
Both workflows create [build provenance attestations](https://docs.github.com/en/actions/concepts/security/artifact-attestations) for what they publish.
If one of them fails, it can be run again for the same tag from the Actions tab, using the current version of the workflow.
