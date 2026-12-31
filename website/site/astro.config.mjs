import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
	site: 'https://jkwok678.github.io',
	base: process.env.SITE_BASE || '/gpui-kit-ai',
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
						{ label: 'ToolCallGroup', slug: 'components/tool-call-group' },
						{ label: 'TerminalOutput', slug: 'components/terminal-output' },
						{ label: 'Approval', slug: 'components/approval' },
						{ label: 'Plan', slug: 'components/plan' },
						{ label: 'PromptInput', slug: 'components/prompt-input' },
						{ label: 'ContextUsage', slug: 'components/context-usage' },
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
			customCss: ['./src/styles/custom.css'],
		}),
	],
});
