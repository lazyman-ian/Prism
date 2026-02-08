<script lang="ts">
	import { onMount } from 'svelte';
	import StatsCard from '$lib/components/analytics/StatsCard.svelte';
	import LineChart from '$lib/components/analytics/LineChart.svelte';
	import BarChart from '$lib/components/analytics/BarChart.svelte';
	import PieChart from '$lib/components/analytics/PieChart.svelte';
	import { generateInsights } from '$lib/utils/insights';
	import { getAnalytics } from '$lib/api/analytics';
	import type { Analytics } from '$lib/types/api';
	import {
		TrendingUp,
		Clock,
		MessageSquare,
		Wrench,
		Zap,
		AlertCircle,
		Lightbulb,
		Download
	} from '@lucide/svelte';

	const isTauri = typeof window !== 'undefined' && 'isTauri' in window && !!window.isTauri;

	// Create empty analytics structure
	function createEmptyAnalytics(): Analytics {
		return {
			total_sessions: 0,
			total_duration_ms: 0,
			total_messages: 0,
			total_tool_uses: 0,
			avg_session_duration_ms: 0,
			by_project: {},
			by_tool: {},
			by_date: []
		};
	}

	// Load analytics data
	let analytics = $state<Analytics>(createEmptyAnalytics());
	const insights = $derived(generateInsights(analytics));

	async function loadAnalytics() {
		if (!isTauri) {
			return;
		}

		try {
			const ninetyDaysAgo = Date.now() - 90 * 24 * 60 * 60 * 1000;
			analytics = await getAnalytics([ninetyDaysAgo, Date.now()]);
		} catch (error) {
			console.error('Failed to load analytics:', error);
		}
	}

	onMount(() => {
		loadAnalytics();
	});

	// Active tab
	let activeTab = $state<'overview' | 'tokens' | 'time' | 'tools' | 'cost'>('overview');

	// Date range filter (last 30 days by default)
	let dateRange = $state<'7d' | '30d' | '90d' | 'all'>('30d');

	// Format duration
	function formatDuration(ms: number): string {
		const hours = Math.floor(ms / (60 * 60 * 1000));
		const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
		if (hours > 0) return `${hours}h ${minutes}m`;
		return `${minutes}m`;
	}

	// Format number with K/M suffix
	function formatNumber(num: number): string {
		if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
		if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
		return num.toString();
	}

	// Calculate trends (mock % changes)
	const sessionsTrend = 12.5;
	const tokensTrend = 8.3;
	const costTrend = -2.1; // Cost decreased (good!)
	const durationTrend = 5.7;

	// Prepare chart data
	const tokenTrendData = $derived(analytics.by_date.map((d) => d.message_count));
	const tokenTrendLabels = $derived(
		analytics.by_date.map((d) => {
			const date = new Date(d.date);
			return `${date.getMonth() + 1}/${date.getDate()}`;
		})
	);

	const sessionTrendData = $derived(analytics.by_date.map((d) => d.session_count));

	// Duration histogram (mock data - sessions by duration)
	const durationBuckets = [
		'<15m',
		'15-30m',
		'30-60m',
		'1-2h',
		'2-4h',
		'4-8h',
		'>8h'
	];
	const durationHistogram = [23, 45, 67, 89, 34, 12, 5]; // Mock data

	// Top tools for bar chart
	const topToolsData = $derived(
		Object.values(analytics.by_tool)
			.sort((a, b) => b.use_count - a.use_count)
			.slice(0, 10)
	);
	const toolNames = $derived(topToolsData.map((t) => t.tool_name));
	const toolCounts = $derived(topToolsData.map((t) => t.use_count));

	// Tool categories for pie chart
	const toolCategories = [
		{ label: 'File Ops', value: 2845 + 1678 + 2123, color: 'rgb(71, 150, 227)' }, // Read+Write+Edit
		{ label: 'Search', value: 789 + 456, color: 'rgb(16, 163, 127)' }, // Glob+Grep
		{ label: 'Execution', value: 1456, color: 'rgb(222, 115, 86)' }, // Bash
		{ label: 'Research', value: 123 + 89, color: 'rgb(145, 119, 199)' }, // WebSearch+WebFetch
		{ label: 'Other', value: 234 + 30, color: 'rgb(234, 179, 8)' } // Task+AskUserQuestion
	];

	// Export to CSV
	function exportToCSV() {
		const csvData = [
			['Date', 'Sessions', 'Duration (ms)', 'Messages'],
			...analytics.by_date.map((d) => [
				d.date,
				d.session_count,
				d.total_duration_ms,
				d.message_count
			])
		];

		const csvContent =
			'data:text/csv;charset=utf-8,' + csvData.map((row) => row.join(',')).join('\n');
		const link = document.createElement('a');
		link.setAttribute('href', encodeURI(csvContent));
		link.setAttribute('download', `analytics-${dateRange}.csv`);
		document.body.appendChild(link);
		link.click();
		document.body.removeChild(link);
	}
</script>

<svelte:head>
	<title>Analytics - Prism</title>
</svelte:head>

<div class="space-y-6">
	<!-- Page Header -->
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold">Analytics</h1>
			<p class="mt-1 text-sm text-muted-foreground">
				Comprehensive insights into your Claude Code usage patterns
			</p>
		</div>
		<div class="flex items-center gap-2">
			<!-- Date Range Filter -->
			<select
				bind:value={dateRange}
				class="rounded-lg border border-border bg-card px-3 py-2 text-sm"
			>
				<option value="7d">Last 7 days</option>
				<option value="30d">Last 30 days</option>
				<option value="90d">Last 90 days</option>
				<option value="all">All time</option>
			</select>
			<!-- Export Button -->
			<button
				onclick={exportToCSV}
				class="flex items-center gap-2 rounded-lg border border-border bg-card px-3 py-2 text-sm hover:bg-accent"
			>
				<Download class="h-4 w-4" />
				Export CSV
			</button>
		</div>
	</div>

	<!-- Tab Navigation -->
	<div class="flex gap-2 border-b border-border">
		<button
			onclick={() => (activeTab = 'overview')}
			class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'overview'
				? 'border-b-2 border-primary text-primary'
				: 'text-muted-foreground hover:text-foreground'}"
		>
			Overview
		</button>
		<button
			onclick={() => (activeTab = 'tokens')}
			class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'tokens'
				? 'border-b-2 border-primary text-primary'
				: 'text-muted-foreground hover:text-foreground'}"
		>
			Token Analysis
		</button>
		<button
			onclick={() => (activeTab = 'time')}
			class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'time'
				? 'border-b-2 border-primary text-primary'
				: 'text-muted-foreground hover:text-foreground'}"
		>
			Time Analysis
		</button>
		<button
			onclick={() => (activeTab = 'tools')}
			class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'tools'
				? 'border-b-2 border-primary text-primary'
				: 'text-muted-foreground hover:text-foreground'}"
		>
			Tool Usage
		</button>
		<button
			onclick={() => (activeTab = 'cost')}
			class="px-4 py-2 text-sm font-medium transition-colors {activeTab === 'cost'
				? 'border-b-2 border-primary text-primary'
				: 'text-muted-foreground hover:text-foreground'}"
		>
			Cost Analysis
		</button>
	</div>

	<!-- Tab Content -->
	{#if activeTab === 'overview'}
		<!-- Overview Stats -->
		<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-4">
			<StatsCard
				title="Total Sessions"
				value={formatNumber(analytics.total_sessions)}
				change={sessionsTrend}
				changeLabel="vs previous period"
				icon={MessageSquare}
			/>
			<StatsCard
				title="Total Tokens"
				value={formatNumber(analytics.total_messages)}
				change={tokensTrend}
				changeLabel="vs previous period"
				icon={TrendingUp}
			/>
			<StatsCard
				title="Total Duration"
				value={formatDuration(analytics.total_duration_ms)}
				change={durationTrend}
				changeLabel="vs previous period"
				icon={Clock}
			/>
			<StatsCard
				title="Tool Uses"
				value={formatNumber(analytics.total_tool_uses)}
				change={15.2}
				changeLabel="vs previous period"
				icon={Wrench}
			/>
		</div>

		<!-- Charts Grid -->
		<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
			<!-- Session Trend -->
			<div class="rounded-lg border border-border bg-card p-6">
				<LineChart
					data={sessionTrendData}
					labels={tokenTrendLabels}
					title="Sessions Over Time"
					color="rgb(71, 150, 227)"
					height={250}
				/>
			</div>

			<!-- Token Trend -->
			<div class="rounded-lg border border-border bg-card p-6">
				<LineChart
					data={tokenTrendData}
					labels={tokenTrendLabels}
					title="Token Usage Over Time"
					color="rgb(16, 163, 127)"
					height={250}
				/>
			</div>
		</div>

		<!-- Insights Panel -->
		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-4 flex items-center gap-2">
				<Zap class="h-5 w-5 text-prism-peach" />
				<h2 class="text-lg font-semibold">AI-Generated Insights</h2>
			</div>
			<div class="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-3">
				{#each insights as insight}
					{@const Icon =
						insight.type === 'warning'
							? AlertCircle
							: insight.type === 'tip'
								? Lightbulb
								: Zap}
					{@const bgColor =
						insight.type === 'warning'
							? 'bg-prism-peach/10'
							: insight.type === 'tip'
								? 'bg-prism-blue/10'
								: 'bg-prism-emerald/10'}
					{@const iconColor =
						insight.type === 'warning'
							? 'text-prism-peach'
							: insight.type === 'tip'
								? 'text-prism-blue'
								: 'text-prism-emerald'}
					<div class="flex gap-3 rounded-lg {bgColor} p-4">
						<Icon class="h-5 w-5 {iconColor} flex-shrink-0 mt-0.5" />
						<div class="min-w-0 flex-1">
							<p class="text-sm font-medium">{insight.title}</p>
							<p class="mt-1 text-xs text-muted-foreground">{insight.description}</p>
							{#if insight.value}
								<p class="mt-2 text-xs font-semibold {iconColor}">{insight.value}</p>
							{/if}
						</div>
					</div>
				{/each}
			</div>
		</div>
	{:else if activeTab === 'tokens'}
		<!-- Token Analysis -->
		<div class="space-y-4">
			<div class="rounded-lg border border-border bg-card p-6">
				<LineChart
					data={tokenTrendData}
					labels={tokenTrendLabels}
					title="Daily Token Consumption"
					color="rgb(16, 163, 127)"
					height={300}
				/>
			</div>

			<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
				<div class="rounded-lg border border-border bg-card p-6">
					<h3 class="mb-4 text-lg font-semibold">Token Distribution by Project</h3>
					<div class="space-y-3">
						{#each Object.values(analytics.by_project)
							.sort((a, b) => b.session_count - a.session_count)
							.slice(0, 5) as project}
							{@const maxCount = Math.max(
								...Object.values(analytics.by_project).map((p) => p.session_count)
							)}
							{@const percentage = (project.session_count / maxCount) * 100}
							<div class="space-y-1">
								<div class="flex items-center justify-between text-sm">
									<span class="font-medium">{project.project_name}</span>
									<span class="text-muted-foreground">{project.session_count} sessions</span>
								</div>
								<div class="h-2 w-full overflow-hidden rounded-full bg-muted">
									<div class="h-full bg-primary transition-all" style:width="{percentage}%"></div>
								</div>
							</div>
						{/each}
					</div>
				</div>

				<div class="rounded-lg border border-border bg-card p-6">
					<h3 class="mb-4 text-lg font-semibold">Top Sessions by Token Count</h3>
					<p class="text-sm text-muted-foreground">
						(Feature pending: Backend integration for per-session token tracking)
					</p>
				</div>
			</div>
		</div>
	{:else if activeTab === 'time'}
		<!-- Time Analysis -->
		<div class="space-y-4">
			<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
				<div class="rounded-lg border border-border bg-card p-6">
					<BarChart
						data={durationHistogram}
						labels={durationBuckets}
						title="Session Duration Distribution"
						color="rgb(145, 119, 199)"
						height={300}
					/>
				</div>

				<div class="rounded-lg border border-border bg-card p-6">
					<LineChart
						data={sessionTrendData}
						labels={tokenTrendLabels}
						title="Sessions Per Day"
						color="rgb(71, 150, 227)"
						height={300}
					/>
				</div>
			</div>

			<div class="rounded-lg border border-border bg-card p-6">
				<h3 class="mb-4 text-lg font-semibold">Time-of-Day Usage Pattern (Heatmap)</h3>
				<p class="text-sm text-muted-foreground">
					(Feature pending: Hourly timestamp data from backend)
				</p>
			</div>
		</div>
	{:else if activeTab === 'tools'}
		<!-- Tool Usage -->
		<div class="space-y-4">
			<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
				<div class="rounded-lg border border-border bg-card p-6">
					<BarChart
						data={toolCounts}
						labels={toolNames}
						title="Top 10 Tools by Usage Count"
						color="rgb(71, 150, 227)"
						height={350}
					/>
				</div>

				<div class="rounded-lg border border-border bg-card p-6">
					<PieChart data={toolCategories} title="Tool Category Distribution" size={280} />
				</div>
			</div>

			<div class="rounded-lg border border-border bg-card p-6">
				<h3 class="mb-4 text-lg font-semibold">Tool Performance Details</h3>
				<div class="overflow-x-auto">
					<table class="w-full text-sm">
						<thead>
							<tr class="border-b border-border">
								<th class="pb-2 text-left font-medium">Tool</th>
								<th class="pb-2 text-right font-medium">Usage Count</th>
								<th class="pb-2 text-right font-medium">Avg Duration</th>
								<th class="pb-2 text-right font-medium">Success Rate</th>
							</tr>
						</thead>
						<tbody class="divide-y divide-border">
							{#each topToolsData as tool}
								<tr class="hover:bg-muted/50">
									<td class="py-2 font-medium">{tool.tool_name}</td>
									<td class="py-2 text-right text-muted-foreground">
										{formatNumber(tool.use_count)}
									</td>
									<td class="py-2 text-right text-muted-foreground">
										{tool.avg_duration_ms}ms
									</td>
									<td class="py-2 text-right">
										<span
											class="rounded-full px-2 py-0.5 text-xs {tool.success_rate >= 0.95
												? 'bg-prism-emerald/20 text-prism-emerald'
												: tool.success_rate >= 0.9
													? 'bg-prism-peach/20 text-prism-peach'
													: 'bg-red-500/20 text-red-500'}"
										>
											{(tool.success_rate * 100).toFixed(1)}%
										</span>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>
		</div>
	{:else if activeTab === 'cost'}
		<!-- Cost Analysis -->
		<div class="space-y-4">
			<div class="grid grid-cols-1 gap-4 md:grid-cols-3">
				<StatsCard
					title="Estimated Total Cost"
					value="$127.50"
					change={costTrend}
					changeLabel="vs previous period"
					trend="down"
				/>
				<StatsCard title="Avg Cost/Session" value="$0.54" change={-5.3} trend="down" />
				<StatsCard title="This Month" value="$42.30" change={8.2} trend="up" />
			</div>

			<div class="rounded-lg border border-border bg-card p-6">
				<p class="text-sm text-muted-foreground">
					Cost analysis requires pricing data integration. This feature will calculate estimated
					costs based on token usage and model pricing (Opus/Sonnet/Haiku rates).
				</p>
				<div class="mt-4">
					<h4 class="mb-2 text-sm font-medium">Pricing Reference (per 1M tokens):</h4>
					<ul class="space-y-1 text-sm text-muted-foreground">
						<li>• Claude Opus: $15 input / $75 output</li>
						<li>• Claude Sonnet: $3 input / $15 output</li>
						<li>• Claude Haiku: $0.25 input / $1.25 output</li>
					</ul>
				</div>
			</div>
		</div>
	{/if}
</div>
