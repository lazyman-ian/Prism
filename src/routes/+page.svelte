<script lang="ts">
	import KPICard from '$lib/components/dashboard/KPICard.svelte';
	import RecentSessionsList from '$lib/components/dashboard/RecentSessionsList.svelte';
	import ActivityHeatmap from '$lib/components/dashboard/ActivityHeatmap.svelte';
	import LineChart from '$lib/components/analytics/LineChart.svelte';
	import mockDashboardStats from '$lib/mocks/dashboard';
	import mockAnalytics from '$lib/mocks/analytics';
	import { generateInsights } from '$lib/utils/insights';
	import { TrendingUp, Zap, AlertCircle, Lightbulb } from '@lucide/svelte';

	// Load dashboard data (using mock for now)
	const stats = $state(mockDashboardStats);
	const analytics = $state(mockAnalytics);

	// Generate insights from analytics
	const insights = $derived(generateInsights(analytics));

	// Prepare token trend data (last 30 days)
	const tokenTrendData = $derived(analytics.by_date.map(d => d.message_count));
	const tokenTrendLabels = $derived(analytics.by_date.map(d => {
		const date = new Date(d.date);
		return `${date.getMonth() + 1}/${date.getDate()}`;
	}));

	// Format duration helper
	function formatDuration(ms: number): string {
		const hours = Math.floor(ms / (60 * 60 * 1000));
		const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
		if (hours > 0) return `${hours}h ${minutes}m`;
		return `${minutes}m`;
	}

	// Calculate Today's Sessions from analytics
	const todaySessions = $derived.by(() => {
		const today = new Date().toISOString().split('T')[0];
		const todayData = stats.activityHeatmap.find((d) => d.date === today);
		return todayData?.count ?? 0;
	});

	// Memoize sparkline data (generate once, not on every render)
	const sparklines = $state({
		totalSessions: Array.from({ length: 8 }, () => Math.floor(Math.random() * stats.totalSessions * 0.5) + stats.totalSessions * 0.5),
		activeProjects: Array.from({ length: 8 }, () => Math.floor(Math.random() * stats.activeProjects * 0.5) + stats.activeProjects * 0.5),
		todaySessions: Array.from({ length: 8 }, () => Math.floor(Math.random() * 2.5) + 2.5),
		avgDuration: Array.from({ length: 8 }, () => Math.floor(Math.random() * 40) + 40)
	});

	// Responsive heatmap days (per ui-designer's recommendation)
	let windowWidth = $state(1440); // Default for SSR
	const heatmapDays = $derived(windowWidth >= 1440 ? 90 : 30);
	const filteredHeatmap = $derived(stats.activityHeatmap.slice(-heatmapDays));

	// Update window width on client side
	$effect(() => {
		if (typeof window !== 'undefined') {
			windowWidth = window.innerWidth;
			const handleResize = () => {
				windowWidth = window.innerWidth;
			};
			window.addEventListener('resize', handleResize);
			return () => window.removeEventListener('resize', handleResize);
		}
	});
</script>

<svelte:head>
	<title>Dashboard - Claude Session Manager</title>
</svelte:head>

<div class="space-y-6">
	<!-- Page Header -->
	<div class="flex items-center justify-between">
		<h1 class="text-2xl font-bold">Dashboard</h1>
		<div class="text-sm text-muted-foreground">
			Last indexed: 2 minutes ago
		</div>
	</div>

	<!-- KPI Cards Row -->
	<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-4">
		<KPICard
			title="Total Sessions"
			value={stats.totalSessions}
			trend={stats.sessionsTrend}
			trendLabel="+{Math.floor(stats.totalSessions * stats.sessionsTrend / 100)}"
			sparkline={sparklines.totalSessions}
		/>
		<KPICard
			title="Active Projects"
			value={stats.activeProjects}
			trend={20}
			trendLabel="+2"
			sparkline={sparklines.activeProjects}
		/>
		<KPICard
			title="Today's Sessions"
			value={todaySessions}
			trend={67}
			trendLabel="+2"
			sparkline={sparklines.todaySessions}
		/>
		<KPICard
			title="Avg Session Duration"
			value={formatDuration(stats.avgSessionDuration)}
			trend={-11}
			trendLabel="-10m"
			sparkline={sparklines.avgDuration}
		/>
	</div>

	<!-- Token Trend & Quick Insights Row (NEW) -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
		<!-- Token Consumption Trend (spans 2 columns) -->
		<div class="rounded-lg border border-border bg-card p-6 lg:col-span-2">
			<div class="mb-4 flex items-center justify-between">
				<div class="flex items-center gap-2">
					<TrendingUp class="h-5 w-5 text-primary" />
					<h2 class="text-lg font-semibold">Token Consumption (Last 30 Days)</h2>
				</div>
				<a href="/analytics" class="text-sm text-primary hover:underline">View details →</a>
			</div>
			<LineChart
				data={tokenTrendData}
				labels={tokenTrendLabels}
				color="rgb(59, 130, 246)"
				height={200}
				showGrid={true}
				showDots={false}
			/>
		</div>

		<!-- Quick Insights Panel -->
		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-4 flex items-center gap-2">
				<Zap class="h-5 w-5 text-yellow-500" />
				<h2 class="text-lg font-semibold">Quick Insights</h2>
			</div>
			<div class="space-y-3">
				{#each insights.slice(0, 3) as insight}
					{@const Icon = insight.type === 'warning' ? AlertCircle : insight.type === 'tip' ? Lightbulb : Zap}
					{@const iconColor = insight.type === 'warning' ? 'text-orange-500' : insight.type === 'tip' ? 'text-blue-500' : 'text-green-500'}
					<div class="flex gap-3 rounded-lg bg-muted/50 p-3">
						<Icon class="h-4 w-4 {iconColor} flex-shrink-0 mt-0.5" />
						<div class="min-w-0 flex-1">
							<p class="text-sm font-medium">{insight.title}</p>
							<p class="mt-1 text-xs text-muted-foreground">{insight.description}</p>
						</div>
					</div>
				{/each}
			</div>
			<a href="/analytics" class="mt-3 block text-center text-xs text-primary hover:underline">
				View all insights →
			</a>
		</div>
	</div>

	<!-- Recent Activity Row -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
		<!-- Activity Heatmap -->
		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-4 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Activity Heatmap</h2>
				<a href="/analytics" class="text-sm text-primary hover:underline">View full history →</a>
			</div>
			<ActivityHeatmap data={filteredHeatmap} />
			<div class="mt-2 text-center text-xs text-muted-foreground">
				{heatmapDays} days
			</div>
		</div>

		<!-- Recent Sessions -->
		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-4 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Recent Sessions</h2>
				<a href="/sessions" class="text-sm text-primary hover:underline">View All →</a>
			</div>
			<RecentSessionsList sessions={stats.recentSessions} totalCount={stats.totalSessions} />
		</div>
	</div>

	<!-- Charts Row -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
		<!-- Tool Usage Chart -->
		<div class="rounded-lg border border-border bg-card p-6">
			<h2 class="mb-4 text-lg font-semibold">Tool Usage Distribution</h2>
			<div class="space-y-3">
				{#each stats.topTools.slice(0, 5) as tool}
					{@const maxCount = Math.max(...stats.topTools.map((t) => t.count))}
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

		<!-- Daily Duration Chart (Placeholder) -->
		<div class="rounded-lg border border-border bg-card p-6">
			<h2 class="mb-4 text-lg font-semibold">Daily Duration (30 days)</h2>
			<div class="flex h-48 items-center justify-center rounded-lg bg-muted text-sm text-muted-foreground">
				Chart Placeholder
				<br />
				(LayerChart pending dependency resolution)
			</div>
		</div>
	</div>
</div>
