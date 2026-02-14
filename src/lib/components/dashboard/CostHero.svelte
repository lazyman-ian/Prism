<script lang="ts">
	import type { CostAnalytics } from '$lib/types/api';

	interface CostHeroProps {
		cost: CostAnalytics;
		previousPeriodCost?: number;
	}

	let { cost, previousPeriodCost }: CostHeroProps = $props();

	function formatUSD(amount: number): string {
		if (amount >= 1000) return `$${(amount / 1000).toFixed(1)}K`;
		if (amount >= 100) return `$${amount.toFixed(0)}`;
		if (amount >= 1) return `$${amount.toFixed(2)}`;
		return `$${amount.toFixed(3)}`;
	}

	function formatTokens(count: number): string {
		if (count >= 1_000_000_000) return `${(count / 1_000_000_000).toFixed(1)}B`;
		if (count >= 1_000_000) return `${(count / 1_000_000).toFixed(1)}M`;
		if (count >= 1_000) return `${(count / 1_000).toFixed(1)}K`;
		return `${count}`;
	}

	const changePercent = $derived(
		previousPeriodCost && previousPeriodCost > 0
			? Math.round(((cost.total_cost_usd - previousPeriodCost) / previousPeriodCost) * 100)
			: 0
	);

	const models = $derived(
		Object.entries(cost.by_model)
			.sort(([, a], [, b]) => b.total_cost_usd - a.total_cost_usd)
	);

	const totalTokens = $derived(
		cost.total_input_tokens + cost.total_output_tokens +
		cost.total_cache_creation_tokens + cost.total_cache_read_tokens
	);

	function normalizeModelName(model: string): string {
		if (model.includes('opus')) return 'Opus';
		if (model.includes('haiku')) return 'Haiku';
		return 'Sonnet';
	}

	const modelColors: Record<string, string> = {
		'Opus': 'bg-prism-peach',
		'Sonnet': 'bg-prism-purple',
		'Haiku': 'bg-prism-blue',
	};
</script>

<div class="relative overflow-hidden rounded-lg border border-border bg-gradient-to-r from-prism-purple/5 via-card to-card p-6">
	<div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
		<!-- Main cost number -->
		<div class="flex items-baseline gap-3">
			<span class="text-5xl font-bold tracking-tight text-foreground">
				{formatUSD(cost.total_cost_usd)}
			</span>
			<div class="flex flex-col">
				<span class="text-sm text-muted-foreground">total spend</span>
				{#if changePercent !== 0}
					<span class="text-xs {changePercent > 0 ? 'text-prism-peach' : 'text-prism-emerald'}">
						{changePercent > 0 ? '+' : ''}{changePercent}% vs prev period
					</span>
				{/if}
			</div>
		</div>

		<!-- Token summary -->
		<div class="flex gap-6 text-sm">
			<div class="flex flex-col items-center">
				<span class="text-lg font-semibold text-foreground">{formatTokens(totalTokens)}</span>
				<span class="text-xs text-muted-foreground">total tokens</span>
			</div>
			<div class="flex flex-col items-center">
				<span class="text-lg font-semibold text-prism-emerald">{formatUSD(cost.cache_savings_usd)}</span>
				<span class="text-xs text-muted-foreground">cache saved</span>
			</div>
		</div>
	</div>

	<!-- Model breakdown bar -->
	{#if models.length > 0}
		<div class="mt-4">
			<div class="mb-2 flex items-center gap-4 text-xs text-muted-foreground">
				{#each models as [modelName, stats]}
					{@const name = normalizeModelName(modelName)}
					<div class="flex items-center gap-1.5">
						<div class="h-2 w-2 rounded-full {modelColors[name] ?? 'bg-muted-foreground'}"></div>
						<span>{name}: {formatUSD(stats.total_cost_usd)}</span>
					</div>
				{/each}
			</div>
			<div class="flex h-2 overflow-hidden rounded-full bg-muted">
				{#each models as [modelName, stats]}
					{@const name = normalizeModelName(modelName)}
					{@const width = cost.total_cost_usd > 0 ? (stats.total_cost_usd / cost.total_cost_usd) * 100 : 0}
					<div
						class="{modelColors[name] ?? 'bg-muted-foreground'} transition-all"
						style:width="{width}%"
						title="{name}: {formatUSD(stats.total_cost_usd)}"
					></div>
				{/each}
			</div>
		</div>
	{/if}
</div>
