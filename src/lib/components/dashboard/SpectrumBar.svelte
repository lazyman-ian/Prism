<script lang="ts">
	import type { CostAnalytics } from '$lib/types/api';

	interface SpectrumBarProps {
		cost: CostAnalytics;
	}

	let { cost }: SpectrumBarProps = $props();

	function formatTokens(count: number): string {
		if (count >= 1_000_000) return `${(count / 1_000_000).toFixed(1)}M`;
		if (count >= 1_000) return `${(count / 1_000).toFixed(1)}K`;
		return `${count}`;
	}

	const total = $derived(
		cost.total_input_tokens + cost.total_output_tokens +
		cost.total_cache_creation_tokens + cost.total_cache_read_tokens
	);

	const segments = $derived([
		{
			label: 'Input',
			tokens: cost.total_input_tokens,
			color: 'bg-prism-purple',
			textColor: 'text-prism-purple',
		},
		{
			label: 'Cache Read',
			tokens: cost.total_cache_read_tokens,
			color: 'bg-prism-blue',
			textColor: 'text-prism-blue',
		},
		{
			label: 'Cache Create',
			tokens: cost.total_cache_creation_tokens,
			color: 'bg-prism-emerald',
			textColor: 'text-prism-emerald',
		},
		{
			label: 'Output',
			tokens: cost.total_output_tokens,
			color: 'bg-prism-peach',
			textColor: 'text-prism-peach',
		},
	].filter(s => s.tokens > 0));

	let hoveredSegment = $state<string | null>(null);
</script>

<div class="rounded-lg border border-border bg-card p-4">
	<div class="mb-3 flex items-center justify-between">
		<h3 class="text-sm font-semibold">Token Spectrum</h3>
		<span class="text-xs text-muted-foreground">{formatTokens(total)} total</span>
	</div>

	<!-- Spectrum bar -->
	<div class="flex h-6 overflow-hidden rounded-full bg-muted">
		{#each segments as segment}
			{@const pct = total > 0 ? (segment.tokens / total) * 100 : 0}
			{#if pct > 0}
				<div
					class="{segment.color} transition-all cursor-pointer {hoveredSegment === segment.label ? 'opacity-100 brightness-110' : 'opacity-85'}"
					style:width="{pct}%"
					onmouseenter={() => hoveredSegment = segment.label}
					onmouseleave={() => hoveredSegment = null}
					title="{segment.label}: {formatTokens(segment.tokens)} ({pct.toFixed(1)}%)"
				></div>
			{/if}
		{/each}
	</div>

	<!-- Legend -->
	<div class="mt-3 flex flex-wrap gap-x-4 gap-y-1">
		{#each segments as segment}
			{@const pct = total > 0 ? (segment.tokens / total) * 100 : 0}
			<div
				class="flex items-center gap-1.5 text-xs transition-opacity {hoveredSegment && hoveredSegment !== segment.label ? 'opacity-40' : ''}"
			>
				<div class="h-2 w-2 rounded-full {segment.color}"></div>
				<span class="{segment.textColor} font-medium">{segment.label}</span>
				<span class="text-muted-foreground">{formatTokens(segment.tokens)} ({pct.toFixed(0)}%)</span>
			</div>
		{/each}
	</div>
</div>
