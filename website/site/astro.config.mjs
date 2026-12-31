import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { COMPONENT_GROUPS } from './src/lib/component-groups.mjs';
import { API_DOCS_URL, CHANNEL, IS_MASTER, REPO_URL, SITE_ROOT } from './src/lib/site-meta.mjs';

const head = [];
if (CHANNEL !== 'dev') {
	// All versions share these files, so that old ones learn about new releases.
	head.push(
		{ tag: 'link', attrs: { rel: 'stylesheet', href: `${SITE_ROOT}version-switcher.css` } },
		{ tag: 'script', attrs: { src: `${SITE_ROOT}version-switcher.js`, defer: true } }
	);
}
if (CHANNEL === 'release' || IS_MASTER) {
	// Search engines should send people to the latest release.
	head.push({ tag: 'meta', attrs: { name: 'robots', content: 'noindex, follow' } });
}

export default defineConfig({
	site: 'https://jkwok678.github.io',
	base: process.env.SITE_BASE || SITE_ROOT,
	integrations: [
		starlight({
			title: 'gpui-kit-ai',
			description: 'Unofficial AI interface components for GPUI, built on GPUI Kit.',
			social: [
				{
					icon: 'github',
					label: 'GitHub',
					href: REPO_URL,
				},
				{
					icon: 'open-book',
					label: 'docs.rs',
					href: API_DOCS_URL,
				},
				{
					icon: 'seti:rust',
					label: 'crates.io',
					href: 'https://crates.io/crates/gpui-kit-ai',
				},
			],
			sidebar: [
				{ label: 'Getting Started', slug: 'getting-started' },
				{ label: 'Playground', slug: 'playground' },
				{
					label: 'Components',
					items: COMPONENT_GROUPS.map((group) => ({
						label: group.name,
						items: group.components
							// The sidebar lists pages, not the sections on them.
							.filter((component) => !component.section)
							.map(({ name, page }) => ({ label: name, slug: `components/${page}` })),
					})),
				},
				{
					label: 'Guides',
					items: [
						{ label: 'State and Callbacks', slug: 'guides/state-and-callbacks' },
						{ label: 'Wiring an Agent', slug: 'guides/wiring-an-agent' },
						{ label: 'Theming', slug: 'guides/theming' },
					],
				},
				{ label: 'Changelog', slug: 'changelog' },
			],
			customCss: ['./src/styles/custom.css'],
			head,
			components: {
				SiteTitle: './src/components/SiteTitle.astro',
				Banner: './src/components/Banner.astro',
			},
			// The pages of a release can differ from the ones on master.
			...(IS_MASTER && { editLink: { baseUrl: `${REPO_URL}/edit/master/website/site/` } }),
		}),
	],
});
