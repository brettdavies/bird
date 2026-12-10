<!-- Canonical version: 2026.11.03 (generic) -->
# Post-release verification: `bird`

Operational post-flight checklist. Runs **after** the `release/v<version> → main` PR merges and you push the tag (`git
push origin vX.Y.Z`) per [`RELEASES.md` § Tagging and publishing](./RELEASES.md#tagging-and-publishing). Verifies that
the tag-triggered pipeline landed cleanly across `release.yml` → `homebrew-tap` → `finalize-release.yml`, and that the
published artifacts resolve on the public distribution channels.

Companion to [`RELEASES-PREFLIGHT.md`](./RELEASES-PREFLIGHT.md), which gates the release-branch cut. Both docs follow
the same go/no-go shape: every box is explicit, an unchecked or red item holds the next release (or motivates a hotfix).

## Quick start: run the automated gates

```bash
scripts/release/postflight.sh all
```

The script (`scripts/release/postflight.sh`) is a verbatim copy of the github-repo-setup skill's template and covers the
automatable post-tag gates: `release.yml` end-to-end, homebrew-tap dispatch, `finalize-release.yml` callback, GitHub
Release `make_latest` flip, crates.io publish verification, and the `main → dev` backport check.
Install-on-fresh-machine smokes (`cargo install`, `brew install`, `cargo binstall`) are documented but not driven from
the script: running them on the local dev machine pollutes its toolchain and doesn't actually exercise the fresh-machine
semantics. Drive those on a throwaway container or a sibling machine.

`--env staging|prod` is optional and defaults to `prod`. bird is a single-env CLI, so every gate behaves identically and
the flag can be ignored; the `surface-smoke` gate auto-SKIPs because no `scripts/release/surface-smoke.sh` is vendored
(there is no deployed surface to smoke).

Sub-commands let you re-run one verification in isolation:

| Sub-command     | What it checks                                                                                                                      | Source of truth                           |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------- |
| `release`       | the `release.yml` run titled `Release vX.Y.Z`, which the tag's push dispatches onto `main`, concluded `"success"`                   | `gh run view`                             |
| `tap`           | `brettdavies/homebrew-tap`'s `update-formula` run titled `Update bird to vX.Y.Z` ran SUCCESS; it lands the bump on the tap's `main` | `gh run list -R brettdavies/homebrew-tap` |
| `finalize`      | `finalize-release.yml` callback ran in this repo (cross-repo dispatch loop closed)                                                  | `gh run list -e repository_dispatch`      |
| `make-latest`   | GitHub Release `vX.Y.Z` is non-draft, non-prerelease, and `releases/latest` resolves to it                                          | `gh api /releases/latest`                 |
| `crates`        | `crates.io` shows `bird vX.Y.Z` published (`cargo search bird` returns the tag)                                                     | `crates.io` index API                     |
| `tags`          | Each workspace library's tag sits on the binary tag's commit; SKIPs for bird, which publishes no library                            | `git rev-parse`                           |
| `backport`      | the backport's subject (`chore(release): sync dev after <tag>`) on `dev` or a merged PR's title                                     | `gh pr list --base dev --state merged`    |
| `surface-smoke` | auto-SKIPs: bird vendors no `surface-smoke.sh`                                                                                      | n/a                                       |
| `all`           | every above                                                                                                                         | all of the above                          |

The `tap` and `finalize` gates accept only downstream runs created at or after this tag's `release.yml` run, and SKIP
until that run exists: the tap repo is shared across every CLI, so a name-only match would return another release's runs
while this one is still queued. The `tap` gate also SKIPs when no workflow under `.github/workflows/` calls the
`rust-release.yml` reusable or sends `update-formula` itself; bird's `release.yml` calls the reusable.

Flags:

- `--env staging|prod`: target environment (default: `prod`); ignored here
- `--repo OWNER/REPO`: override the auto-detected nameWithOwner
- `--tap-repo OWNER/REPO`: override the homebrew-tap repo (default: `brettdavies/homebrew-tap`)
- `--tag vX.Y.Z`: override auto-detection (default: `v` plus the `Cargo.toml` version, falling back to the newest
  `v[0-9]*` tag)
- `--crate NAME`: override the crate name for the `crates` gate (default: `Cargo.toml` `[package].name`)
- `--staging-url URL` / `--prod-url URL`: surface-smoke URLs; unused here

## Checklist

Run once the tag is pushed.

- [ ] **`release.yml` green end-to-end.** The run is the one titled `Release vX.Y.Z`, which `gh run list --workflow
  release.yml --event workflow_dispatch --limit 3` lists. `gh run watch <id> --exit-status` then verify with `gh run
  view <id> --json conclusion --jq .conclusion` because the watcher exit code alone is not authoritative (a completed
  watcher is not a green watcher). Builds the seven cross-compile targets, publishes to crates.io via OIDC Trusted
  Publishing, and dispatches `update-formula` into the homebrew-tap. Run `scripts/release/postflight.sh release` for the
  automated check.
- [ ] **Homebrew-tap dispatch landed.** `gh run list -R brettdavies/homebrew-tap --limit 5` should show a recent `Update
  bird to v<version>` run SUCCESS. Its `land` job pushes the formula bump to tap `main` as one commit with no bottle,
  since bird's formula installs this release's archives. Run `scripts/release/postflight.sh tap` for the automated
  check.
- [ ] **`finalize-release.yml` callback ran.** After the formula lands, the tap dispatches back to this repo and the
  callback flips the GitHub Release `make_latest: true`. Check `gh run list -e repository_dispatch --limit 3`; expect a
  `finalize-release` SUCCESS. Run `scripts/release/postflight.sh finalize` for the automated check.
- [ ] **GitHub Release marked latest.** `gh api repos/brettdavies/bird/releases/latest --jq .tag_name` returns `vX.Y.Z`,
  not the previous tag. Confirms `finalize-release.yml` actually flipped the flag. Run `scripts/release/postflight.sh
  make-latest` for the automated check.
- [ ] **`crates.io` shows the new version published.** `cargo search bird` lists the new version. Run
  `scripts/release/postflight.sh crates` for the automated index check.
- [ ] **`cargo install bird --version <new>`** on a clean environment resolves and runs. Drive on a fresh container or a
  sibling machine so the local `~/.cargo/bin` isn't polluted. Confirms the crates.io publish landed all package data and
  `cargo install` can reconstruct the binary from source.
- [ ] **`brew update && brew install brettdavies/tap/bird`** on a fresh prefix resolves the new version and `bird
  --version` reports the new tag. Drive on a throwaway prefix (`HOMEBREW_PREFIX=/tmp/brew-postflight-X brew ...`).
  Confirms the homebrew-tap end of the cross-repo dispatch chain landed cleanly and the downloaded archive matches the
  checksum the formula pins. There is no bottle to check: the tap verified each archive against this repo's attestation
  before it pinned the checksum, and the archive check below repeats that from outside CI.
- [ ] **`cargo binstall bird`** (without `--version`) resolves to the new tag and installs the matching prebuilt binary.
  Confirms the GitHub Release asset layout (binary + completions + licenses, `bird-<target>.tar.gz` naming per
  `[package.metadata.binstall]`) matches binstall's asset-resolution rules. Drive on a clean container.
- [ ] **A release archive verifies against its attestation.** `release.yml` verifies every published file in its
  `verify-attestations` job and withholds the Homebrew dispatch when one fails; this is the same check from outside CI.
  Download one archive of the release and run the commands below. The reusable workflow is the signer, so `--repo` alone
  fails; the `--signer-workflow` flag names it. The verdict is the exit status of `gh attestation verify`: 0 is a pass,
  and a pass prints nothing when stdout is not a terminal. The `--format json` form prints the signer workflow and the
  source commit, and that commit must be the one the last command prints for the tag. A failure with a green
  `release.yml` means the attestation jobs were skipped: check that `release.yml` still passes `attest: true` and grants
  `attestations: write`.

  ```bash
  gh release download v<X.Y.Z> --repo brettdavies/bird --pattern 'bird-x86_64-unknown-linux-gnu.tar.gz'
  gh attestation verify bird-x86_64-unknown-linux-gnu.tar.gz --repo brettdavies/bird \
    --signer-workflow brettdavies/.github/.github/workflows/rust-release.yml
  echo "verify exit=$?"
  gh attestation verify bird-x86_64-unknown-linux-gnu.tar.gz --repo brettdavies/bird \
    --signer-workflow brettdavies/.github/.github/workflows/rust-release.yml --format json \
    --jq '.[].verificationResult.signature.certificate | "signer=\(.buildSignerURI)\ncommit=\(.sourceRepositoryDigest)"'
  gh api repos/brettdavies/bird/commits/v<X.Y.Z> --jq .sha
  ```

- [ ] **Last-good identifier recorded.** Before the release goes live, note the three identifiers a rollback needs
  somewhere reachable under incident pressure: the previous crate version on crates.io (`cargo search bird`), the
  previous GitHub Release tag (`gh api repos/brettdavies/bird/releases/latest --jq .tag_name`), and the formula bump
  commit on `brettdavies/homebrew-tap` `main` (`git log -1 --format=%H -- Formula/bird.rb`). Commands are in
  [`RELEASES.md` § Rollback](./RELEASES.md#rollback).
- [ ] **Rollback path confirmed.** If this release is bad, roll back at the surface first (`cargo yank`, re-point
  `releases/latest`, revert the formula bump), then land a `fix` or `revert` through the normal `dev` to `release/*` to
  `main` flow so `main` reconverges with what is live.
- [ ] **Sync `dev` with the release** via the PR `scripts/sync-dev-after-release.sh` opens, merged to `dev`.
  `scripts/sync-dev-after-release.sh v<X.Y.Z>` cuts the branch, writes the released version into `Cargo.toml`, refreshes
  the crate's `Cargo.lock` entry offline, copies `CHANGELOG.md` from `main`, adopts the release-prep edits it discovers
  since the previous tag, and opens the PR; merge it once CI is green. Contested paths (both branches moved them) are
  listed and withheld: run with `--dry-run` first to see both lists without creating a branch, then name the contested
  paths to take with `--only PATH` (see
  [`RELEASES.md` § After publish](./RELEASES.md#after-publish-sync-dev-with-the-release)). Keeps the next release's
  PREFLIGHT `diff-B` step quiet so a real missed change stands out instead of hiding in expected divergence noise.

  The gate (`scripts/release/postflight.sh backport`) is signal-agnostic about which files moved: it looks for the
  subject the script gives the backport, `chore(release): sync dev after <tag>` (its PR title and squash commit) or
  `chore(release): backport <tag> artifacts to dev` (its commit), first on `dev`'s first-parent history, so a backport
  committed without a PR counts, then among merged PRs to `dev`. A feature PR that only mentions the version does not
  count. Its SKIP and FAIL name the sync command to run.

  ```bash
  scripts/sync-dev-after-release.sh v<X.Y.Z>
  ```

## Related docs

- [`RELEASES-PREFLIGHT.md`](./RELEASES-PREFLIGHT.md): pre-cut go/no-go checklist (runs BEFORE this one).
- [`RELEASES.md`](./RELEASES.md): operational runbook for the full release lifecycle.
- [`RELEASES-RATIONALE.md`](./RELEASES-RATIONALE.md): release-flow rationale.
