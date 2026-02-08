<script lang="ts">
	interface Props {
		title: string;
		value: string | number;
		change?: number; // Percentage change
		changeLabel?: string;
		icon?: any; // Lucide icon component
		trend?: 'up' | 'down' | 'neutral';
	}

	let { title, value, change, changeLabel, icon: Icon, trend }: Props = $props();

	// Auto-detect trend from change if not provided
	const computedTrend = $derived(
		trend || (change && change > 0 ? 'up' : change && change < 0 ? 'down' : 'neutral')
	);

	const trendColor = $derived(
		computedTrend === 'up'
			? 'text-prism-emerald'
			: computedTrend === 'down'
				? 'text-destructive'
				: 'text-muted-foreground'
	);
</script>

<div class="rounded-lg border border-border bg-card p-4 hover:border-primary/50 transition-colors">
	<div class="flex items-start justify-between">
		<div class="flex-1">
			<p class="text-sm text-muted-foreground">{title}</p>
			<div class="mt-2 flex items-baseline gap-2">
				<p class="text-2xl font-bold">{value}</p>
				{#if change !== undefined}
					<span class="text-sm {trendColor}">
						{change > 0 ? '+' : ''}{change.toFixed(1)}%
					</span>
				{/if}
			</div>
			{#if changeLabel}
				<p class="mt-1 text-xs text-muted-foreground">{changeLabel}</p>
			{/if}
		</div>
		{#if Icon}
			<div class="rounded-lg bg-primary/10 p-2">
				<Icon class="h-5 w-5 text-primary" />
			</div>
		{/if}
	</div>
</div>
