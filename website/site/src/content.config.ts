import fs from 'node:fs';
import { defineCollection } from 'astro:content';
import { docsLoader } from '@astrojs/starlight/loaders';
import { docsSchema } from '@astrojs/starlight/schema';

const docs = docsLoader();

export const collections = {
	docs: defineCollection({
		loader: {
			name: 'docs-and-changelog',
			async load(context) {
				await docs.load(context);

				// The crate's changelog, without its introduction and unreleased heading.
				const changelog = fs.readFileSync('../../CHANGELOG.md', 'utf8');
				const body = changelog.slice(changelog.search(/^## \[\d/m));
				const id = 'changelog';
				const data = await context.parseData({
					id,
					data: {
						title: 'Changelog',
						description: 'What changed in each release of gpui-kit-ai.',
						tableOfContents: { maxHeadingLevel: 2 },
						editUrl: false,
					},
				});
				context.store.set({
					id,
					data,
					body,
					filePath: 'src/content/docs/changelog.md',
					rendered: await context.renderMarkdown(body),
				});
			},
		},
		schema: docsSchema(),
	}),
};
