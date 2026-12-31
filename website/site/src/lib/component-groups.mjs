// The groups match the modules in the crate's `src/`. The sidebar and the home
// page both read them, so a new component only has to be added here.

/**
 * @typedef {object} Component
 * @property {string} name
 * @property {string} page The page's name in `content/docs/components/`.
 * @property {string} [section] The heading on that page, if the component shares it.
 * @property {string} description
 */

/** @type {{ name: string, description: string, components: Component[] }[]} */
export const COMPONENT_GROUPS = [
	{
		name: 'Activity',
		description: 'What the agent is doing, and what it asks before it goes on.',
		components: [
			{
				name: 'Reasoning',
				page: 'reasoning',
				description:
					"The model's thinking, with shimmer while streaming and natural duration phrasing once done.",
			},
			{
				name: 'ToolCall',
				page: 'tool-call',
				description:
					'One tool call, its status icon and label, and collapsible arguments or results.',
			},
			{
				name: 'ToolCallGroup',
				page: 'tool-call-group',
				description: 'Several tool calls folded under one header that sums them up.',
			},
			{
				name: 'Plan',
				page: 'plan',
				description: "The agent's steps and a progress counter that counts only completed steps.",
			},
			{
				name: 'Approval',
				page: 'approval',
				description:
					'Ask before the agent acts, with prominence rules that never make Always Allow primary.',
			},
			{
				name: 'RunError',
				page: 'run-error',
				description: 'Why the agent had to stop, with the original error and a way to try again.',
			},
			{
				name: 'Checkpoint',
				page: 'checkpoint',
				description: 'A point in the conversation that the user can go back to.',
			},
		],
	},
	{
		name: 'Coding',
		description: "What the agent did to the user's code.",
		components: [
			{
				name: 'TerminalOutput',
				page: 'terminal-output',
				description: 'A command, its colored output, and its exit code.',
			},
			{
				name: 'ChangedFiles',
				page: 'changed-files',
				description: 'The files that changed, with line counts, to look through, keep, or undo.',
			},
		],
	},
	{
		name: 'Answers',
		description: 'What belongs to the text the agent answers with.',
		components: [
			{
				name: 'Sources',
				page: 'sources',
				description: 'What an answer is based on, such as web pages or files, numbered to refer to.',
			},
		],
	},
	{
		name: 'Prompt',
		description: 'Where the user writes, and what belongs around it.',
		components: [
			{
				name: 'PromptInput',
				page: 'prompt-input',
				description:
					'Auto-growing textarea with Enter to send, Shift+Enter for newlines, and a stop state.',
			},
			{
				name: 'PromptPicker',
				page: 'prompt-input',
				section: 'promptpicker',
				description: 'A menu in the prompt input for the model, effort, or another setting.',
			},
			{
				name: 'Suggestions',
				page: 'suggestions',
				description: 'Prompts that the user can pick instead of writing one.',
			},
			{
				name: 'MessageQueue',
				page: 'message-queue',
				description: 'Messages that wait until the agent is done, to send now, edit, or remove.',
			},
			{
				name: 'ContextUsage',
				page: 'context-usage',
				description: "How full the model's context window is, with details such as the cost.",
			},
		],
	},
];
