import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

const siteBase = process.env.SITE_BASE || '/gpui-kit-ai';
const siteChannel = process.env.SITE_CHANNEL === 'main' ? 'main' : 'release';
const siteVersion = process.env.SITE_VERSION || (siteChannel === 'main' ? 'main' : 'v0.1.0');

export default defineConfig({
	site: 'https://jkwok678.github.io',
	base: siteBase,
	vite: {
		define: {
			__SITE_CHANNEL__: JSON.stringify(siteChannel),
			__SITE_VERSION__: JSON.stringify(siteVersion),
		},
	},
	integrations: [
		starlight({
			title: 'gpui-kit-ai',
			description: 'Unofficial AI interface components for GPUI, built on GPUI Kit.',
			social: [
				{
					icon: 'github',
					label: 'GitHub',
					href: 'https://github.com/jkwok678/gpui-kit-ai',
				},
				{
					icon: 'open-book',
					label: 'docs.rs',
					href: 'https://docs.rs/gpui-kit-ai',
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
					items: [
						{ label: 'Reasoning', slug: 'components/reasoning' },
						{ label: 'ToolCall', slug: 'components/tool-call' },
						{ label: 'Approval', slug: 'components/approval' },
						{ label: 'Plan', slug: 'components/plan' },
						{ label: 'PromptInput', slug: 'components/prompt-input' },
					],
				},
				{
					label: 'Guides',
					items: [
						{ label: 'State and Callbacks', slug: 'guides/state-and-callbacks' },
						{ label: 'Wiring an Agent', slug: 'guides/wiring-an-agent' },
						{ label: 'Theming', slug: 'guides/theming' },
					],
				},
			],
			components: {
				Banner: './src/components/VersionBanner.astro',
				SocialIcons: './src/components/VersionSelect.astro',
			},
			customCss: ['./src/styles/custom.css'],
		}),
	],
});
