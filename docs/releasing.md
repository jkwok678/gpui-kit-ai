# Releasing

[release-plz](https://release-plz.dev) publishes to crates.io from the `release`
jobs in [`ci.yml`](../.github/workflows/ci.yml).

1. Merge changes to `master` as usual. Once the checks pass, a release pull
   request opens or updates with the next version and its changelog.
2. Check the version and edit the changelog if needed. Breaking changes need a
   new minor version while the crate is at 0.x.
3. Merge the pull request. Once the checks pass again, that version is published,
   tagged and added to the GitHub releases.

If publishing fails, rerun the failed job. A published version cannot be
replaced: yank it with `cargo yank` and release a fix.

## Documentation site

[`pages.yml`](../.github/workflows/pages.yml) builds the Astro site and live
WASM demos and deploys them to GitHub Pages:

- Every crate release triggers `pages.yml` automatically after `release`
  succeeds.
- For docs-only fixes (or the initial launch before the next release), run the
  **Pages** workflow manually via `workflow_dispatch`.

## One-time setup

- In the repository's Actions settings, allow GitHub Actions to create pull requests.
- In the repository's Pages settings, set the build and deployment source to **GitHub Actions**.
- Publish the first version with `cargo publish`. crates.io only accepts trusted
  publishing for crates that already exist.
- In the crate's settings on crates.io, add a trusted publisher for the
  repository `jkwok678/gpui-kit-ai` and the workflow `ci.yml`.
