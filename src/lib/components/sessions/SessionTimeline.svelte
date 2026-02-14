<script lang="ts">
	import type { Session, TokenUsage } from '$lib/types/backend';
	import { formatTime } from '$lib/utils/format';

	interface SessionTimelineProps {
		session: Session;
		tokenUsages: TokenUsage[];
	}

	let { session, tokenUsages }: SessionTimelineProps = $props();

	interface Marker {
		id: string;
		kind: 'user' | 'assistant' | 'tool-success' | 'tool-failed';
		timestamp: number;
		label: string;
		anchorId: string;
	}

	const markers = $derived.by(() => {
		const items: Marker[] = [];

		session.messages.forEach(msg => {
			if (msg.type === 'user' || msg.type === 'assistant') {
				items.push({
					id: `msg-marker-${msg.id}`,
					kind: msg.type as 'user' | 'assistant',
					timestamp: msg.timestamp,
					label: msg.type === 'user' ? 'User' : 'Assistant',
					anchorId: `msg-${msg.id}`
				});
			}
		});

		session.tool_uses.forEach(tool => {
			items.push({
				id: `tool-marker-${tool.id}`,
				kind: tool.success === false ? 'tool-failed' : 'tool-success',
				timestamp: tool.timestamp,
				label: tool.tool_name,
				anchorId: `msg-${tool.id}`
			});
		});

		return items.sort((a, b) => a.timestamp - b.timestamp);
	});

	const timeRange = $derived.by(() => {
		if (markers.length === 0) return { start: 0, end: 0, duration: 0 };
		const start = markers[0]!.timestamp;
		const end = markers[markers.length - 1]!.timestamp;
		return { start, end, duration: Math.max(end - start, 1) };
	});

	const totalCost = $derived(
		tokenUsages.length > 0
			? tokenUsages.reduce((sum, u) => sum + u.cost_usd, 0)
			: 0
	);

	const costGradientPath = $derived.by(() => {
		if (tokenUsages.length === 0 || totalCost === 0) return '';
		const sorted = [...tokenUsages].sort((a, b) => a.timestamp - b.timestamp);
		let cumulative = 0;
		const pts: Array<{ x: number; y: number }> = [];
		for (const u of sorted) {
			cumulative += u.cost_usd;
			const x = positionPercent(u.timestamp);
			const y = barHeight - (cumulative / totalCost) * (barHeight * 0.6);
			pts.push({ x, y });
		}
		if (pts.length === 0) return '';
		const first = pts[0]!;
		const last = pts[pts.length - 1]!;
		return `M${first.x},${barHeight} ${pts.map(p => `L${p.x},${p.y}`).join(' ')} L${last.x},${barHeight} Z`;
	});

	const padding = { left: 12, right: 12 };
	const barHeight = 40;

	function positionPercent(timestamp: number): number {
		if (timeRange.duration === 0) return 50;
		return ((timestamp - timeRange.start) / timeRange.duration) * 100;
	}

	function markerColor(kind: Marker['kind']): string {
		switch (kind) {
			case 'user': return 'bg-prism-blue';
			case 'assistant': return 'bg-prism-purple';
			case 'tool-success': return 'bg-prism-emerald';
			case 'tool-failed': return 'bg-prism-peach';
		}
	}

	let hoveredMarker = $state<Marker | null>(null);

	function scrollToMessage(anchorId: string) {
		const el = document.getElementById(anchorId);
		if (el) {
			el.scrollIntoView({ behavior: 'smooth', block: 'center' });
			el.classList.add('ring-2', 'ring-prism-purple/50');
			setTimeout(() => el.classList.remove('ring-2', 'ring-prism-purple/50'), 2000);
		}
	}
</script>

<div class="rounded-lg border border-border bg-card">
	<div class="flex items-center justify-between border-b border-border px-4 py-2">
		<h3 class="text-sm font-semibold">Session Rhythm</h3>
		<div class="flex items-center gap-3 text-[10px] text-muted-foreground">
			<div class="flex items-center gap-1">
				<span class="inline-block h-2 w-2 rounded-full bg-prism-blue"></span>
				<span>User</span>
			</div>
			<div class="flex items-center gap-1">
				<span class="inline-block h-2 w-2 rounded-full bg-prism-purple"></span>
				<span>Assistant</span>
			</div>
			<div class="flex items-center gap-1">
				<span class="inline-block h-2 w-2 rounded-full bg-prism-emerald"></span>
				<span>Tool OK</span>
			</div>
			<div class="flex items-center gap-1">
				<span class="inline-block h-2 w-2 rounded-full bg-prism-peach"></span>
				<span>Tool Fail</span>
			</div>
		</div>
	</div>

	{#if markers.length === 0}
		<div class="flex h-[80px] items-center justify-center text-sm text-muted-foreground">
			No timeline data available
		</div>
	{:else}
		<div class="px-4 py-3">
			<!-- Timeline bar -->
			<div
				class="relative"
				style="height: {barHeight}px; padding-left: {padding.left}px; padding-right: {padding.right}px"
			>
				<!-- Background track -->
				<div class="absolute inset-x-3 top-1/2 h-1 -translate-y-1/2 rounded-full bg-muted/50"></div>

				<!-- Cost gradient overlay -->
				{#if costGradientPath}
					<svg
						class="pointer-events-none absolute inset-x-3 inset-y-0"
						viewBox="0 0 100 {barHeight}"
						preserveAspectRatio="none"
					>
						<defs>
							<linearGradient id="cost-grad" x1="0%" y1="0%" x2="0%" y2="100%">
								<stop offset="0%" stop-color="hsl(260, 42%, 62%)" stop-opacity="0.15" />
								<stop offset="100%" stop-color="hsl(260, 42%, 62%)" stop-opacity="0" />
							</linearGradient>
						</defs>
						<path d={costGradientPath} fill="url(#cost-grad)" />
					</svg>
				{/if}

				<!-- Markers -->
				{#each markers as marker}
					{@const pct = positionPercent(marker.timestamp)}
					<button
						class="group/marker absolute top-1/2 -translate-x-1/2 -translate-y-1/2 cursor-pointer"
						style="left: calc({padding.left}px + {pct}% * (1 - {(padding.left + padding.right) / 100}))"
						onclick={() => scrollToMessage(marker.anchorId)}
						onmouseenter={() => (hoveredMarker = marker)}
						onmouseleave={() => (hoveredMarker = null)}
						title="{marker.label} at {formatTime(marker.timestamp)}"
					>
						<span
							class="block h-3 w-1.5 rounded-sm transition-transform {markerColor(marker.kind)} group-hover/marker:scale-y-150"
						></span>
					</button>
				{/each}
			</div>

			<!-- Time labels -->
			<div class="mt-1 flex justify-between text-[10px] text-muted-foreground" style="padding-left: {padding.left}px; padding-right: {padding.right}px">
				<span>{formatTime(timeRange.start)}</span>
				<span>{formatTime(timeRange.end)}</span>
			</div>

			<!-- Hover tooltip -->
			{#if hoveredMarker}
				<div class="mt-1 text-center text-[11px] text-muted-foreground">
					<span class="inline-flex items-center gap-1">
						<span class="inline-block h-1.5 w-1.5 rounded-full {markerColor(hoveredMarker.kind)}"></span>
						<span class="font-medium">{hoveredMarker.label}</span>
						<span>at {formatTime(hoveredMarker.timestamp)}</span>
					</span>
				</div>
			{/if}
		</div>
	{/if}
</div>
