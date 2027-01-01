import fs from 'node:fs';
import path from 'node:path';

// The build runs in website/site, both locally and in CI.
const read = (file) => fs.readFileSync(path.resolve(process.cwd(), file), 'utf8');

export const REPO_URL = 'https://github.com/jkwok678/gpui-kit-ai';

/** The version in the crate's Cargo.toml, such as `0.2.0`. */
export const CRATE_VERSION = read('../../Cargo.toml').match(/^version = "(.+)"$/m)[1];

/**
 * What this build is for: `latest` is the site's root, `release` is the
 * permanent copy of one release, and `master` is the code that is not released
 * yet. Local builds are `dev`.
 *
 * @type {'latest' | 'release' | 'master' | 'dev'}
 */
export const CHANNEL = /** @type {any} */ (process.env.SITE_CHANNEL || 'dev');

export const IS_MASTER = CHANNEL === 'master';

/** Where to find the code that these docs are about. */
export const SOURCE_URL = `${REPO_URL}/blob/${
	CHANNEL === 'latest' || CHANNEL === 'release' ? `v${CRATE_VERSION}` : 'master'
}/`;

// docs.rs only has releases.
export const API_DOCS_URL = `https://docs.rs/gpui-kit-ai${IS_MASTER ? '' : `/${CRATE_VERSION}`}`;

export const INSTALL_COMMAND = IS_MASTER
	? `cargo add gpui-kit-ai --git ${REPO_URL}`
	: 'cargo add gpui-kit-ai';

/** The same as `INSTALL_COMMAND`, as a line in Cargo.toml. */
export const DEPENDENCY = IS_MASTER
	? `gpui-kit-ai = { git = "${REPO_URL}" }`
	: `gpui-kit-ai = "${CRATE_VERSION}"`;

/** What the version picker shows before its list has loaded. */
export const VERSION_LABEL = IS_MASTER ? 'master' : `v${CRATE_VERSION}`;

/** Where all versions of the site live, whichever version this is. */
export const SITE_ROOT = '/gpui-kit-ai/';

/**
 * The size and hash of the WASM demo, or null when it is not built.
 *
 * @returns {{ hash: string, rawBytes: number, gzipBytes: number } | null}
 */
export function loadDemoMeta() {
	try {
		return JSON.parse(read('public/demo/demo-meta.json'));
	} catch {
		return null;
	}
}
