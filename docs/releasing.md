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

[`pages.yml`](../.github/workflows/pages.yml) deploys GitHub Pages with the
latest release at `/` and unreleased `master` at `/main/`.

- Merges to `master` update `/main/`; release merges also update `/`.
- To deploy docs-only fixes to `/` between releases, run the **Pages** workflow
  manually with `refresh_stable` enabled.

## One-time setup

- In the repository's Actions settings, allow GitHub Actions to create pull requests.
- In the repository's Pages settings, set the build and deployment source to
  **GitHub Actions**.
- Publish the first version with `cargo publish`. crates.io only accepts trusted
  publishing for crates that already exist.
- In the crate's settings on crates.io, add a trusted publisher for the
  repository `jkwok678/gpui-kit-ai` and the workflow `ci.yml`.
