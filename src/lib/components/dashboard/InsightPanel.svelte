<script lang="ts">
	import type { CostAnalytics } from '$lib/types/api';
	import type { Analytics } from '$lib/types/api';
	import { AlertCircle, Lightbulb, TrendingUp, DollarSign, Clock, Zap } from '@lucide/svelte';

	interface InsightPanelProps {
		cost: CostAnalytics;
		analytics: Analytics;
	}

	let { cost, analytics }: InsightPanelProps = $props();

	interface CostInsight {
		type: 'warning' | 'tip' | 'success' | 'info';
		title: string;
		description: string;
		icon: typeof AlertCircle;
	}

	const insights = $derived.by((): CostInsight[] => {
		const result: CostInsight[] = [];

		// Cache efficiency insight
		const totalInput = cost.total_input_tokens + cost.total_cache_creation_tokens + cost.total_cache_read_tokens;
		const cacheRate = totalInput > 0 ? cost.total_cache_read_tokens / totalInput : 0;

		if (cacheRate > 0.5) {
			result.push({
				type: 'success',
				title: `Cache hit rate: ${(cacheRate * 100).toFixed(0)}%`,
				description: `Saving ${formatUSD(cost.cache_savings_usd)} through prompt caching.`,
				icon: TrendingUp,
			});
		} else if (cacheRate < 0.2 && cost.total_input_tokens > 10000) {
			result.push({
				type: 'tip',
				title: `Low cache hit rate: ${(cacheRate * 100).toFixed(0)}%`,
				description: 'Consider using /compact more often to improve caching.',
				icon: Lightbulb,
			});
		}

		// Opus usage warning
		const models = Object.entries(cost.by_model);
		const opusEntry = models.find(([m]) => m.includes('opus'));
		if (opusEntry) {
			const [, opusStats] = opusEntry;
			const opusRatio = cost.total_cost_usd > 0 ? opusStats.total_cost_usd / cost.total_cost_usd : 0;
			if (opusRatio > 0.5) {
				result.push({
					type: 'warning',
					title: `Opus is ${(opusRatio * 100).toFixed(0)}% of spend`,
					description: `${formatUSD(opusStats.total_cost_usd)} on Opus. Consider Sonnet for routine tasks.`,
					icon: DollarSign,
				});
			}
		}

		// Daily spend trend
		if (cost.by_date.length >= 7) {
			const recent3 = cost.by_date.slice(-3).reduce((s, d) => s + d.total_cost_usd, 0) / 3;
			const prev3 = cost.by_date.slice(-6, -3).reduce((s, d) => s + d.total_cost_usd, 0) / 3;
			if (prev3 > 0 && recent3 > prev3 * 1.5) {
				result.push({
					type: 'warning',
					title: 'Spend trending up',
					description: `Recent daily average ${formatUSD(recent3)} vs ${formatUSD(prev3)} before.`,
					icon: AlertCircle,
				});
			}
		}

		// Session efficiency
		if (analytics.total_sessions > 0 && cost.total_cost_usd > 0) {
			const costPerSession = cost.total_cost_usd / analytics.total_sessions;
			if (costPerSession > 2) {
				result.push({
					type: 'info',
					title: `${formatUSD(costPerSession)} per session`,
					description: 'Average cost per session. Break large tasks into smaller ones.',
					icon: Zap,
				});
			}
		}

		// Active streak
		if (analytics.avg_session_duration_ms > 2 * 60 * 60 * 1000) {
			result.push({
				type: 'tip',
				title: 'Long sessions detected',
				description: 'Sessions over 2 hours. Consider /clear to reset context.',
				icon: Clock,
			});
		}

		return result.slice(0, 4);
	});

	function formatUSD(amount: number): string {
		if (amount >= 100) return `$${amount.toFixed(0)}`;
		if (amount >= 1) return `$${amount.toFixed(2)}`;
		return `$${amount.toFixed(3)}`;
	}

	const typeColors: Record<string, string> = {
		warning: 'text-prism-peach',
		tip: 'text-prism-blue',
		success: 'text-prism-emerald',
		info: 'text-prism-purple',
	};
</script>

<div class="rounded-lg border border-border bg-card p-6">
	<div class="mb-4 flex items-center gap-2">
		<Lightbulb class="h-5 w-5 text-prism-peach" />
		<h2 class="text-lg font-semibold">Cost Insights</h2>
	</div>
	<div class="space-y-3">
		{#each insights as insight}
			<div class="flex gap-3 rounded-lg bg-muted/50 p-3">
				<insight.icon class="h-4 w-4 {typeColors[insight.type] ?? 'text-muted-foreground'} mt-0.5 flex-shrink-0" />
				<div class="min-w-0 flex-1">
					<p class="text-sm font-medium">{insight.title}</p>
					<p class="mt-1 text-xs text-muted-foreground">{insight.description}</p>
				</div>
			</div>
		{/each}
		{#if insights.length === 0}
			<p class="text-sm text-muted-foreground">No cost data yet. Re-index to populate.</p>
		{/if}
	</div>
</div>
