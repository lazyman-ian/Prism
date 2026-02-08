<script lang="ts">
	import type { ToolUse } from '$lib/types/backend';
	import { Icon } from '$lib/components/icons';
	import { formatTime, formatToolDuration } from '$lib/utils/format';

	interface ToolCallCardProps {
		tool: ToolUse;
	}

	let { tool }: ToolCallCardProps = $props();

	let expanded = $state(false);

	function getStatusClass(success: boolean | null): string {
		if (success === null) return 'bg-gray-500/10 text-gray-500 border-gray-500/20';
		return success
			? 'bg-prism-emerald/10 text-prism-emerald border-prism-emerald/20'
			: 'bg-red-500/10 text-red-500 border-red-500/20';
	}

	function getStatusIcon(success: boolean | null): string {
		if (success === null) return 'M8.228 9c.549-1.165 2.03-2 3.772-2 2.21 0 4 1.343 4 3 0 1.4-1.278 2.575-3.006 2.907-.542.104-.994.54-.994 1.093m0 3h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z';
		return success
			? 'M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z'
			: 'M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z';
	}

	async function copyToClipboard(text: string | null) {
		if (!text) return;
		try {
			await navigator.clipboard.writeText(text);
		} catch (err) {
			console.error('Failed to copy:', err);
		}
	}
</script>

<div class="group relative rounded-md border border-border bg-card p-4">
	<div class="flex items-start gap-3">
		<div class="flex-shrink-0">
			<div
				class="flex h-8 w-8 items-center justify-center rounded-full border {getStatusClass(
					tool.success
				)}"
			>
				<Icon size={16}>
					{#snippet children()}
						<path d={getStatusIcon(tool.success)} />
					{/snippet}
				</Icon>
			</div>
		</div>

		<div class="min-w-0 flex-1">
			<div class="flex items-center justify-between">
				<div class="flex items-center gap-2">
					<span class="font-mono text-sm font-semibold">{tool.tool_name}</span>
					<span class="text-xs text-muted-foreground">{formatTime(tool.timestamp)}</span>
				</div>

				<div class="flex items-center gap-2">
					{#if tool.duration_ms !== null}
						<span class="text-xs text-muted-foreground">{formatToolDuration(tool.duration_ms)}</span>
					{/if}

					<button
						onclick={() => (expanded = !expanded)}
						class="flex h-6 w-6 items-center justify-center rounded-md border border-border hover:bg-accent"
						title={expanded ? 'Collapse' : 'Expand'}
					>
						<Icon size={14}>
							{#snippet children()}
								{#if expanded}
									<path d="M5 15l7-7 7 7" />
								{:else}
									<path d="M19 9l-7 7-7-7" />
								{/if}
							{/snippet}
						</Icon>
					</button>
				</div>
			</div>

			{#if tool.input_preview}
				<div class="mt-2">
					<div class="flex items-center justify-between">
						<span class="text-xs text-muted-foreground">Input Preview:</span>
						<button
							onclick={() => copyToClipboard(tool.input_preview)}
							class="flex h-6 items-center gap-1 rounded-md border border-border px-1.5 text-xs hover:bg-accent"
							title="Copy input"
						>
							<Icon size={10}>
								{#snippet children()}
									<path
										d="M16 4h2a2 2 0 012 2v14a2 2 0 01-2 2H6a2 2 0 01-2-2V6a2 2 0 012-2h2M8 4a4 4 0 108 0"
									/>
								{/snippet}
							</Icon>
						</button>
					</div>
					<div class="mt-1 rounded bg-muted/30 p-2 {expanded ? 'max-h-64 overflow-auto' : 'max-h-20 overflow-hidden'}">
						<pre class="text-xs text-muted-foreground whitespace-pre-wrap">{tool.input_preview}</pre>
					</div>
					{#if tool.input_preview.length > 100}
						<button
							onclick={() => (expanded = !expanded)}
							class="mt-1 text-xs text-primary hover:underline"
						>
							{expanded ? 'Show less' : 'Show more'}
						</button>
					{/if}
				</div>
			{/if}
		</div>
	</div>
</div>
