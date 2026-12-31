import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const DEMOS = {
	playground: {
		file: 'playground.rs',
		defaultHeight: '760px',
		displayPath: 'website/demo/src/demos/playground.rs',
	},
	reasoning: {
		file: 'reasoning.rs',
		defaultHeight: '240px',
		displayPath: 'website/demo/src/demos/reasoning.rs',
	},
	'tool-call': {
		file: 'tool_call.rs',
		defaultHeight: '340px',
		displayPath: 'website/demo/src/demos/tool_call.rs',
	},
	'tool-call-group': {
		file: 'tool_call_group.rs',
		defaultHeight: '320px',
		displayPath: 'website/demo/src/demos/tool_call_group.rs',
	},
	'terminal-output': {
		file: 'terminal_output.rs',
		defaultHeight: '340px',
		displayPath: 'website/demo/src/demos/terminal_output.rs',
	},
	'changed-files': {
		file: 'changed_files.rs',
		defaultHeight: '360px',
		displayPath: 'website/demo/src/demos/changed_files.rs',
	},
	sources: {
		file: 'sources.rs',
		defaultHeight: '230px',
		displayPath: 'website/demo/src/demos/sources.rs',
	},
	approval: {
		file: 'approval.rs',
		defaultHeight: '240px',
		displayPath: 'website/demo/src/demos/approval.rs',
	},
	'run-error': {
		file: 'run_error.rs',
		defaultHeight: '370px',
		displayPath: 'website/demo/src/demos/run_error.rs',
	},
	checkpoint: {
		file: 'checkpoint.rs',
		defaultHeight: '330px',
		displayPath: 'website/demo/src/demos/checkpoint.rs',
	},
	plan: {
		file: 'plan.rs',
		defaultHeight: '240px',
		displayPath: 'website/demo/src/demos/plan.rs',
	},
	suggestions: {
		file: 'suggestions.rs',
		defaultHeight: '250px',
		displayPath: 'website/demo/src/demos/suggestions.rs',
	},
	'message-queue': {
		file: 'message_queue.rs',
		defaultHeight: '280px',
		displayPath: 'website/demo/src/demos/message_queue.rs',
	},
	'context-usage': {
		file: 'context_usage.rs',
		defaultHeight: '220px',
		displayPath: 'website/demo/src/demos/context_usage.rs',
	},
	'prompt-input': {
		file: 'prompt_input.rs',
		defaultHeight: '260px',
		displayPath: 'website/demo/src/demos/prompt_input.rs',
	},
} as const;

export type DemoId = keyof typeof DEMOS;

const SNIPPET_START = /^\s*\/\/\s*snippet:start\s*$/;
const SNIPPET_END = /^\s*\/\/\s*snippet:end\s*$/;

function resolveDemoPath(demo: DemoId): string {
	const { file } = DEMOS[demo];
	const candidates = [
		path.resolve(process.cwd(), '../demo/src/demos', file),
		path.resolve(process.cwd(), 'website/demo/src/demos', file),
		path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../demo/src/demos', file),
	];

	for (const candidate of candidates) {
		if (fs.existsSync(candidate)) {
			return candidate;
		}
	}

	throw new Error(
		`Missing demo source for "${demo}". Looked in:\n${candidates.map((c) => `  - ${c}`).join('\n')}`
	);
}

function dedent(lines: string[]): string {
	// Trim leading and trailing blank lines.
	let start = 0;
	while (start < lines.length && lines[start].trim() === '') start++;
	let end = lines.length;
	while (end > start && lines[end - 1].trim() === '') end--;

	const trimmed = lines.slice(start, end);
	let minIndent = Infinity;
	for (const line of trimmed) {
		if (line.trim() === '') continue;
		const match = line.match(/^[ \t]*/);
		const indent = match ? match[0].length : 0;
		if (indent < minIndent) minIndent = indent;
	}

	if (!Number.isFinite(minIndent) || minIndent === 0) {
		return trimmed.join('\n');
	}

	return trimmed.map((line) => (line.trim() === '' ? '' : line.slice(minIndent))).join('\n');
}

export function extractSnippet(source: string, demo: DemoId): string {
	const lines = source.split(/\r?\n/);
	const startIdx = lines.findIndex((line) => SNIPPET_START.test(line));
	if (startIdx === -1) {
		throw new Error(`Demo "${demo}" (${DEMOS[demo].displayPath}) is missing "// snippet:start".`);
	}

	const endIdx = lines.findIndex((line, i) => i > startIdx && SNIPPET_END.test(line));
	if (endIdx === -1) {
		throw new Error(`Demo "${demo}" (${DEMOS[demo].displayPath}) is missing "// snippet:end".`);
	}

	const snippet = dedent(lines.slice(startIdx + 1, endIdx));
	if (!snippet) {
		throw new Error(`Demo "${demo}" (${DEMOS[demo].displayPath}) has an empty snippet block.`);
	}
	return snippet;
}

export function loadDemoSnippet(demo: DemoId): { code: string; title: string; displayPath: string } {
	const filePath = resolveDemoPath(demo);
	const source = fs.readFileSync(filePath, 'utf8');
	return {
		code: extractSnippet(source, demo),
		title: DEMOS[demo].file,
		displayPath: DEMOS[demo].displayPath,
	};
}

export function normalizeBaseUrl(base: string): string {
	return base.endsWith('/') ? base : `${base}/`;
}
