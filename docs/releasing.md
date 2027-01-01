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
WASM demos and deploys them to GitHub Pages after every push to `master` that
passes the checks:

| Path | Docs for |
| --- | --- |
| `/` | The latest release |
| `/v0.2.0/` | Each release, kept for good |
| `/master/` | The code on `master` |

Changes to the site on `master` only reach `/` with the next release.

The docs of a release are built once and kept as `docs-site-<tag>.tar.gz` on its
GitHub release. If that file is missing, the next deployment builds it from the
tag. `website/shared` is different: all versions load the version switcher from
there, so changes to it have to keep working with the docs of old releases.

### Fixing the docs of a release

1. Fix them on `master`, so that the next release has the fix too.
2. Make a branch from the release's tag, add the same fix and push it.
3. Run the **Pages** workflow on `master` with the tag as `rebuild_tag` and the
   branch as `source_ref`.

### Trying all versions locally

`package-release-site.mjs` and `assemble-site.mjs` in `website/scripts` build the
same site as the workflow. Run them without options to see what they need.

## One-time setup

- In the repository's Actions settings, allow GitHub Actions to create pull requests.
- In the repository's Pages settings, set the build and deployment source to **GitHub Actions**.
- Publish the first version with `cargo publish`. crates.io only accepts trusted
  publishing for crates that already exist.
- In the crate's settings on crates.io, add a trusted publisher for the
  repository `jkwok678/gpui-kit-ai` and the workflow `ci.yml`.
