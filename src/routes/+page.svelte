<script lang="ts">
	import { onMount } from 'svelte';
	import KPICard from '$lib/components/dashboard/KPICard.svelte';
	import CostHero from '$lib/components/dashboard/CostHero.svelte';
	import SpectrumBar from '$lib/components/dashboard/SpectrumBar.svelte';
	import InsightPanel from '$lib/components/dashboard/InsightPanel.svelte';
	import RecentSessionsList from '$lib/components/dashboard/RecentSessionsList.svelte';
	import ActivityHeatmap from '$lib/components/dashboard/ActivityHeatmap.svelte';
	import LineChart from '$lib/components/analytics/LineChart.svelte';
	import BarChart from '$lib/components/analytics/BarChart.svelte';
	import RecentActivity from '$lib/components/dashboard/RecentActivity.svelte';
	import { getHistory } from '$lib/api/history';
	import { getAnalytics } from '$lib/api/analytics';
	import { getCostAnalytics } from '$lib/api/cost';
	import { getSessions } from '$lib/api/sessions';
	import type { Analytics, CostAnalytics } from '$lib/types/api';
	import { TrendingUp, Zap } from '@lucide/svelte';

	const isTauri = typeof window !== 'undefined' && 'isTauri' in window && !!window.isTauri;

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

	function createEmptyCostAnalytics(): CostAnalytics {
		return {
			total_cost_usd: 0,
			total_input_tokens: 0,
			total_output_tokens: 0,
			total_cache_creation_tokens: 0,
			total_cache_read_tokens: 0,
			cache_savings_usd: 0,
			by_model: {},
			by_project: {},
			by_date: []
		};
	}

	let analytics = $state<Analytics>(createEmptyAnalytics());
	let costAnalytics = $state<CostAnalytics>(createEmptyCostAnalytics());

	// KPI derived values
	const totalCost = $derived(costAnalytics.total_cost_usd);
	const cacheSavings = $derived(costAnalytics.cache_savings_usd);
	const totalSessions = $derived(analytics.total_sessions);
	const activeProjects = $derived(Object.keys(analytics.by_project).length);

	// Format helpers
	function formatUSD(amount: number): string {
		if (amount >= 1000) return `$${(amount / 1000).toFixed(1)}K`;
		if (amount >= 100) return `$${amount.toFixed(0)}`;
		if (amount >= 1) return `$${amount.toFixed(2)}`;
		return `$${amount.toFixed(3)}`;
	}

	function formatDuration(ms: number): string {
		const hours = Math.floor(ms / (60 * 60 * 1000));
		const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
		if (hours > 0) return `${hours}h ${minutes}m`;
		return `${minutes}m`;
	}

	// Cost trend data (last 30 days)
	const costTrendData = $derived(costAnalytics.by_date.map(d => d.total_cost_usd));
	const costTrendLabels = $derived(costAnalytics.by_date.map(d => {
		const date = new Date(d.date);
		return `${date.getMonth() + 1}/${date.getDate()}`;
	}));

	// Sparklines from analytics (last 8 days)
	const sparklines = $derived.by(() => {
		const byDate = analytics.by_date.slice(-8);
		return {
			totalSessions: byDate.map(d => d.session_count),
			avgDuration: byDate.map(d => d.total_duration_ms > 0 && d.session_count > 0
				? Math.floor(d.total_duration_ms / d.session_count / 60000) : 0)
		};
	});

	const costSparkline = $derived(costAnalytics.by_date.slice(-8).map(d => d.total_cost_usd));
	const savingsSparkline = $derived(costAnalytics.by_date.slice(-8).map(d => {
		return d.total_cost_usd > 0 ? d.total_cost_usd * 0.2 : 0;
	}));

	// Trend calculation
	function calculateTrend(data: number[]): number {
		if (data.length < 14) return 0;
		const last7 = data.slice(-7).reduce((s, v) => s + v, 0);
		const prev7 = data.slice(-14, -7).reduce((s, v) => s + v, 0);
		if (prev7 === 0) return 0;
		return Math.round(((last7 - prev7) / prev7) * 100);
	}

	const costTrend = $derived(calculateTrend(costAnalytics.by_date.map(d => d.total_cost_usd)));
	const sessionsTrend = $derived(calculateTrend(analytics.by_date.map(d => d.session_count)));

	// Heatmap
	let windowWidth = $state(1440);
	const heatmapDays = $derived(windowWidth >= 1440 ? 90 : 30);
	const heatmapData = $derived(
		analytics.by_date.slice(-heatmapDays).map(d => ({
			date: d.date,
			count: d.session_count,
			level: Math.min(4, Math.floor(d.session_count / 2)) as 0 | 1 | 2 | 3 | 4
		}))
	);

	// Recent sessions
	let recentSessions = $state<Array<{ id: string; project: string; duration: number; timestamp: number; status: 'completed' | 'active' }>>([]);

	// Recent activity
	type ActivityType = 'session' | 'task' | 'plan' | 'index' | 'error';
	interface Activity { id: number; action: string; target: string; time: string; type: ActivityType; }
	let recentActivities = $state<Activity[]>([]);

	function formatRelativeTime(timestamp: number): string {
		const diff = Date.now() - timestamp;
		const minutes = Math.floor(diff / 60000);
		if (minutes < 1) return 'Just now';
		if (minutes < 60) return `${minutes} min ago`;
		const hours = Math.floor(minutes / 60);
		if (hours < 24) return `${hours} hr ago`;
		return `${Math.floor(hours / 24)} day${Math.floor(hours / 24) > 1 ? 's' : ''} ago`;
	}

	// Top tools
	const topTools = $derived(
		Object.entries(analytics.by_tool)
			.map(([name, stats]) => ({ name, count: stats.use_count }))
			.sort((a, b) => b.count - a.count)
			.slice(0, 5)
	);

	// Daily Duration (last 7 days)
	const dailyDurationData = $derived(analytics.by_date.slice(-7).map(d => Math.floor(d.total_duration_ms / 60000)));
	const dailyDurationLabels = $derived(analytics.by_date.slice(-7).map(d => {
		const date = new Date(d.date);
		return ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'][date.getDay()] || 'Mon';
	}));

	async function loadData() {
		if (!isTauri) return;

		try {
			const ninetyDaysAgo = Date.now() - 90 * 24 * 60 * 60 * 1000;
			const now = Date.now();

			const [analyticsData, costData, sessionsData, history] = await Promise.all([
				getAnalytics([ninetyDaysAgo, now]),
				getCostAnalytics([ninetyDaysAgo, now]),
				getSessions({ limit: 5, sort_by: 'date', sort_order: 'desc' }),
				getHistory(20),
			]);

			analytics = analyticsData;
			costAnalytics = costData;

			recentSessions = sessionsData.sessions.map(s => ({
				id: s.id,
				project: s.project_name,
				duration: s.duration_ms || 0,
				timestamp: s.started_at,
				status: s.ended_at ? 'completed' as const : 'active' as const
			}));

			recentActivities = history.slice(0, 6).map(entry => {
				const display = entry.display.toLowerCase();
				let type: ActivityType = 'session';
				if (display.includes('task')) type = 'task';
				else if (display.includes('plan')) type = 'plan';
				else if (display.includes('index')) type = 'index';
				else if (display.includes('error')) type = 'error';

				return {
					id: entry.id,
					action: entry.display,
					target: entry.project ?? 'Unknown',
					time: formatRelativeTime(entry.timestamp),
					type
				};
			});
		} catch (error) {
			console.error('Failed to load dashboard data:', error);
		}
	}

	onMount(() => {
		loadData();
		const interval = setInterval(loadData, 60000);
		return () => clearInterval(interval);
	});

	$effect(() => {
		if (typeof window !== 'undefined') {
			windowWidth = window.innerWidth;
			const handleResize = () => { windowWidth = window.innerWidth; };
			window.addEventListener('resize', handleResize);
			return () => window.removeEventListener('resize', handleResize);
		}
	});
</script>

<svelte:head>
	<title>Dashboard - Prism</title>
</svelte:head>

<div class="space-y-6">
	<!-- Page Header -->
	<div class="flex items-center justify-between">
		<h1 class="text-2xl font-bold">Dashboard</h1>
		<div class="text-sm text-muted-foreground">
			{analytics.total_sessions} sessions indexed
		</div>
	</div>

	<!-- Cost Hero Banner -->
	<CostHero cost={costAnalytics} />

	<!-- KPI Cards Row -->
	<div class="grid grid-cols-2 gap-4 lg:grid-cols-4">
		<KPICard
			title="Total Spend"
			value={formatUSD(totalCost)}
			icon="dollarSign"
			iconColor="prism-purple"
			change="{costTrend > 0 ? '+' : ''}{costTrend}%"
			changeType={costTrend > 10 ? 'negative' : costTrend < -10 ? 'positive' : 'neutral'}
			subtitle="vs last week"
			sparkline={costSparkline}
		/>
		<KPICard
			title="Cache Savings"
			value={formatUSD(cacheSavings)}
			icon="zap"
			iconColor="prism-emerald"
			changeType="positive"
			subtitle="saved via caching"
			sparkline={savingsSparkline}
		/>
		<KPICard
			title="Total Sessions"
			value={totalSessions}
			icon="messageSquare"
			iconColor="prism-blue"
			change="{sessionsTrend > 0 ? '+' : ''}{sessionsTrend}%"
			changeType={sessionsTrend >= 0 ? 'positive' : 'negative'}
			subtitle="vs last week"
			sparkline={sparklines.totalSessions}
		/>
		<KPICard
			title="Active Projects"
			value={activeProjects}
			icon="folderOpen"
			iconColor="prism-peach"
			subtitle="{activeProjects} with sessions"
		/>
	</div>

	<!-- Spectrum Bar + Cost Trend -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
		<!-- Cost Trend (2 cols) -->
		<div class="rounded-lg border border-border bg-card p-6 lg:col-span-2">
			<div class="mb-4 flex items-center justify-between">
				<div class="flex items-center gap-2">
					<TrendingUp class="h-5 w-5 text-prism-purple" />
					<h2 class="text-lg font-semibold">Daily Spend</h2>
				</div>
				<a href="/analytics" class="text-sm text-primary hover:underline">View details →</a>
			</div>
			<LineChart
				data={costTrendData}
				labels={costTrendLabels}
				color="rgb(145, 119, 199)"
				height={200}
				showGrid={true}
				showDots={false}
			/>
		</div>

		<!-- Token Spectrum (1 col) -->
		<div class="flex flex-col gap-4">
			<SpectrumBar cost={costAnalytics} />
			<!-- Quick stats under spectrum -->
			<div class="rounded-lg border border-border bg-card p-4">
				<h3 class="mb-2 text-sm font-semibold">Avg Session Duration</h3>
				<span class="text-2xl font-bold">{formatDuration(analytics.avg_session_duration_ms)}</span>
				<div class="mt-1 flex h-6 items-end gap-0.5">
					{#each sparklines.avgDuration as point}
						{@const max = Math.max(...sparklines.avgDuration, 1)}
						<div
							class="flex-1 rounded-sm bg-prism-peach/20 transition-all hover:bg-prism-peach/40"
							style:height="{(point / max) * 100}%"
						></div>
					{/each}
				</div>
			</div>
		</div>
	</div>

	<!-- Insights + Heatmap -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
		<InsightPanel cost={costAnalytics} {analytics} />

		<div class="rounded-lg border border-border bg-card p-6 lg:col-span-2">
			<div class="mb-4 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Activity Heatmap</h2>
				<a href="/analytics" class="text-sm text-primary hover:underline">View full history →</a>
			</div>
			<ActivityHeatmap data={heatmapData} />
			<div class="mt-2 text-center text-xs text-muted-foreground">{heatmapDays} days</div>
		</div>
	</div>

	<!-- Recent Sessions + Activity -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
		<div class="rounded-lg border border-border bg-card p-6 lg:col-span-2">
			<div class="mb-4 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Recent Sessions</h2>
				<a href="/sessions" class="text-sm text-primary hover:underline">View All →</a>
			</div>
			<RecentSessionsList sessions={recentSessions} totalCount={totalSessions} />
		</div>

		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-3 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Recent Activity</h2>
				<Zap class="h-4 w-4 text-muted-foreground" />
			</div>
			<RecentActivity activities={recentActivities} />
		</div>
	</div>

	<!-- Charts Row -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
		<div class="rounded-lg border border-border bg-card p-6">
			<h2 class="mb-4 text-lg font-semibold">Tool Usage Distribution</h2>
			<div class="space-y-3">
				{#each topTools as tool}
					{@const maxCount = Math.max(...topTools.map(t => t.count), 1)}
					{@const percentage = (tool.count / maxCount) * 100}
					<div class="space-y-1">
						<div class="flex items-center justify-between text-sm">
							<span class="font-medium">{tool.name}</span>
							<span class="text-muted-foreground">{tool.count}</span>
						</div>
						<div class="h-2 w-full overflow-hidden rounded-full bg-muted">
							<div class="h-full bg-primary transition-all" style:width="{percentage}%"></div>
						</div>
					</div>
				{/each}
			</div>
		</div>

		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-4 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Daily Duration (Last 7 Days)</h2>
				<div class="text-xs text-muted-foreground">Minutes</div>
			</div>
			<BarChart
				data={dailyDurationData}
				labels={dailyDurationLabels}
				color="rgb(145, 119, 199)"
				height={200}
			/>
		</div>
	</div>
</div>
