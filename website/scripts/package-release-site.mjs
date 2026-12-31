#!/usr/bin/env node
// Builds the docs of one release and packs them for its GitHub release, so that
// later deployments do not have to build old code again.
//
// The archive holds the site twice, because Astro writes the base path into every
// link: `root/` for when it is the latest release, and `versioned/` for its own
// folder. `versioned/` leaves out the demos and screenshots, which are the same.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseArgs } from 'node:util';

const { values } = parseArgs({
	options: { tag: { type: 'string' }, source: { type: 'string' }, out: { type: 'string' } },
});
if (!values.tag || !values.source || !values.out) {
	console.error(
		'Usage: package-release-site.mjs --tag v1.2.3 --source CHECKOUT --out DIR\n' +
			'The checkout needs its WASM demo built and its npm packages installed.'
	);
	process.exit(1);
}

const { tag } = values;
const site = path.resolve(values.source, 'website/site');
const out = path.resolve(values.out);
const staging = fs.mkdtempSync(path.join(os.tmpdir(), 'docs-site-'));

if (!fs.existsSync(path.join(site, 'public/demo/gpui_kit_ai_demo_bg.wasm'))) {
	throw new Error(`Build the WASM demo in ${values.source} first.`);
}

/** Adds the version switcher to releases from before the site had one. */
function addSwitcher(dir, channel) {
	for (const file of fs.readdirSync(dir, { recursive: true })) {
		if (!file.endsWith('.html') || file.startsWith('demo/')) continue;
		const html = fs.readFileSync(path.join(dir, file), 'utf8');
		if (html.includes('version-switcher.js')) continue;
		const tags =
			'<link rel="stylesheet" href="/gpui-kit-ai/version-switcher.css">' +
			'<script src="/gpui-kit-ai/version-switcher.js" defer></script>' +
			(channel === 'release' ? '<meta name="robots" content="noindex, follow">' : '');
		fs.writeFileSync(path.join(dir, file), html.replace('</head>', () => `${tags}</head>`));
	}
}

function build(name, channel, base) {
	execFileSync('npm', ['run', 'build'], {
		cwd: site,
		stdio: 'inherit',
		env: { ...process.env, SITE_BASE: base, SITE_CHANNEL: channel },
	});
	fs.cpSync(path.join(site, 'dist'), path.join(staging, name), { recursive: true });
	addSwitcher(path.join(staging, name), channel);
}

try {
	build('root', 'latest', '/gpui-kit-ai');
	build('versioned', 'release', `/gpui-kit-ai/${tag}`);
	for (const dir of ['demo', 'shots']) {
		fs.rmSync(path.join(staging, 'versioned', dir), { recursive: true });
	}

	fs.mkdirSync(out, { recursive: true });
	const archive = path.join(out, `docs-site-${tag}.tar.gz`);
	execFileSync('tar', ['-czf', archive, '-C', staging, 'root', 'versioned']);
	console.log(`Packed ${archive}`);
} finally {
	fs.rmSync(staging, { recursive: true, force: true });
}
