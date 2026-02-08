<script lang="ts">
	import type { Session, Message, ToolUse } from '$lib/types/backend';
	import { Icon } from '$lib/components/icons';
	import ToolCallCard from './ToolCallCard.svelte';
	import { formatTime } from '$lib/utils/format';

	interface MessageTimelineProps {
		session: Session;
	}

	let { session }: MessageTimelineProps = $props();

	interface TimelineItem {
		type: 'message' | 'tool';
		timestamp: number;
		data: Message | ToolUse;
	}

	const timeline = $derived.by(() => {
		const items: TimelineItem[] = [];

		session.messages.forEach(msg => {
			items.push({ type: 'message', timestamp: msg.timestamp, data: msg });
		});

		session.tool_uses.forEach(tool => {
			items.push({ type: 'tool', timestamp: tool.timestamp, data: tool });
		});

		return items.sort((a, b) => a.timestamp - b.timestamp);
	});

	function getRoleBadgeClass(type: string): string {
		switch (type) {
			case 'user':
				return 'bg-prism-blue/10 text-prism-blue border-prism-blue/20';
			case 'assistant':
				return 'bg-prism-purple/10 text-prism-purple border-prism-purple/20';
			case 'tool_use':
				return 'bg-prism-emerald/10 text-prism-emerald border-prism-emerald/20';
			default:
				return 'bg-muted/50 text-muted-foreground border-border';
		}
	}

	function getRoleIcon(type: string): string {
		switch (type) {
			case 'user':
				return 'M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z';
			case 'assistant':
				return 'M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z';
			case 'tool_use':
				return 'M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z M15 12a3 3 0 11-6 0 3 3 0 016 0z';
			default:
				return 'M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z';
		}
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

<div class="rounded-lg border border-border bg-card">
	<div class="border-b border-border px-4 py-3">
		<h2 class="text-lg font-semibold">
			Message Timeline
			<span class="ml-2 text-sm font-normal text-muted-foreground">
				{timeline.length} items
			</span>
		</h2>
	</div>

	<div class="max-h-[70vh] overflow-y-auto">
		{#if timeline.length === 0}
			<div class="flex h-32 items-center justify-center text-muted-foreground">
				<p>No messages in this session</p>
			</div>
		{:else}
			<div class="space-y-4 p-4">
				{#each timeline as item (item.type === 'message' ? (item.data as Message).id : `tool-${(item.data as ToolUse).id}`)}
					{#if item.type === 'message'}
						{@const msg = item.data as Message}
						<div id="msg-{msg.id}" class="group relative scroll-mt-4">
							<div class="flex gap-3">
								<div class="flex-shrink-0">
									<div
										class="flex h-8 w-8 items-center justify-center rounded-full border {getRoleBadgeClass(
											msg.type
										)}"
									>
										<Icon size={16}>
											{#snippet children()}
												<path d={getRoleIcon(msg.type)} />
											{/snippet}
										</Icon>
									</div>
								</div>

								<div class="min-w-0 flex-1">
									<div class="flex items-center gap-2">
										<span class="text-sm font-medium capitalize">{msg.type}</span>
										<span class="text-xs text-muted-foreground">{formatTime(msg.timestamp)}</span>
									</div>

									{#if msg.content}
										<div class="mt-2 rounded-md bg-muted/30 p-3">
											<pre
												class="whitespace-pre-wrap break-words text-sm">{msg.content}</pre>
										</div>
									{/if}

									{#if msg.tool_name}
										<div class="mt-2 flex items-center gap-2">
											<span class="text-xs text-muted-foreground">Tool:</span>
											<span
												class="rounded bg-primary/10 px-2 py-0.5 text-xs font-medium text-primary"
											>
												{msg.tool_name}
											</span>
										</div>
									{/if}
								</div>

								<button
									onclick={() => copyToClipboard(msg.content)}
									class="invisible h-8 w-8 flex-shrink-0 items-center justify-center rounded-md border border-border hover:bg-accent group-hover:visible"
									title="Copy"
								>
									<Icon size={14}>
										{#snippet children()}
											<path
												d="M16 4h2a2 2 0 012 2v14a2 2 0 01-2 2H6a2 2 0 01-2-2V6a2 2 0 012-2h2M8 4a4 4 0 108 0"
											/>
										{/snippet}
									</Icon>
								</button>
							</div>
						</div>
					{:else if item.type === 'tool'}
						{@const tool = item.data as ToolUse}
						<ToolCallCard {tool} />
					{/if}
				{/each}
			</div>
		{/if}
	</div>
</div>
