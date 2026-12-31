#!/usr/bin/env node
// Puts the latest release at the root, every release in its own folder and the
// build of master in `master/`, with the list of them for the version switcher.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const { values } = parseArgs({
	options: {
		archives: { type: 'string' },
		master: { type: 'string' },
		'master-sha': { type: 'string' },
		out: { type: 'string' },
	},
});
if (!values.archives || !values.master || !values['master-sha'] || !values.out) {
	console.error(
		'Usage: assemble-site.mjs --archives DIR --master DIST --master-sha SHA --out DIR\n' +
			'The archives come from package-release-site.mjs.'
	);
	process.exit(1);
}

const out = path.resolve(values.out);
const shared = fileURLToPath(new URL('../shared', import.meta.url));

const tags = fs
	.readdirSync(values.archives)
	.map((file) => file.match(/^docs-site-(v\d+\.\d+\.\d+)\.tar\.gz$/)?.[1])
	.filter(Boolean)
	.sort((a, b) => b.localeCompare(a, 'en', { numeric: true }));
if (!tags.length) throw new Error(`There are no release archives in ${values.archives}.`);
const [latest] = tags;

/** The pages in a build, as paths relative to its home page. */
function listPages(dir) {
	return fs
		.readdirSync(dir, { recursive: true })
		.filter((file) => path.basename(file) === 'index.html')
		.map((file) => file.slice(0, -'index.html'.length))
		.sort();
}

fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });
const versions = [];

fs.cpSync(values.master, path.join(out, 'master'), { recursive: true });
versions.push({
	id: 'master',
	sha: values['master-sha'],
	pages: listPages(path.join(out, 'master')),
});

const unpacked = path.join(out, '.unpacked');
for (const tag of tags) {
	fs.mkdirSync(unpacked);
	execFileSync('tar', [
		'-xzf',
		path.join(values.archives, `docs-site-${tag}.tar.gz`),
		'-C',
		unpacked,
	]);
	const folder = path.join(out, tag);
	fs.renameSync(path.join(unpacked, 'versioned'), folder);
	for (const dir of ['demo', 'shots']) {
		fs.cpSync(path.join(unpacked, 'root', dir), path.join(folder, dir), { recursive: true });
	}
	versions.push({ id: tag, pages: listPages(folder) });
	if (tag === latest) {
		fs.cpSync(path.join(unpacked, 'root'), out, { recursive: true });
	}
	fs.rmSync(unpacked, { recursive: true });
}

fs.cpSync(shared, out, { recursive: true });
fs.writeFileSync(path.join(out, 'versions.json'), JSON.stringify({ latest, versions }));
fs.writeFileSync(path.join(out, '.nojekyll'), '');
console.log(`Assembled ${versions.map(({ id }) => id).join(', ')} with ${latest} as the latest`);
