<script lang="ts">
	import { onMount } from 'svelte';
	import KPICard from '$lib/components/dashboard/KPICard.svelte';
	import RecentSessionsList from '$lib/components/dashboard/RecentSessionsList.svelte';
	import ActivityHeatmap from '$lib/components/dashboard/ActivityHeatmap.svelte';
	import LineChart from '$lib/components/analytics/LineChart.svelte';
	import BarChart from '$lib/components/analytics/BarChart.svelte';
	import RecentActivity from '$lib/components/dashboard/RecentActivity.svelte';
	import { generateInsights } from '$lib/utils/insights';
	import { getHistory } from '$lib/api/history';
	import { getAnalytics } from '$lib/api/analytics';
	import { getSessions } from '$lib/api/sessions';
	import type { HistoryEntry } from '$lib/types/backend';
	import type { Analytics } from '$lib/types/api';
	import { TrendingUp, Zap, AlertCircle, Lightbulb } from '@lucide/svelte';

	// Dashboard-specific stats type
	interface DashboardStats {
		totalSessions: number;
		activeProjects: number;
		todaySessionTime: number;
		totalToolUses: number;
		avgSessionDuration: number;
		topTools: Array<{ name: string; count: number }>;
		sessionsTrend: number;
		durationTrend: number;
		messagesTrend: number;
		recentSessions: Array<{
			id: string;
			project: string;
			duration: number;
			timestamp: number;
			status: 'completed' | 'active';
		}>;
		activityHeatmap: Array<{
			date: string;
			count: number;
			level: 0 | 1 | 2 | 3 | 4;
		}>;
	}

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

	// Create empty dashboard stats
	function createEmptyStats(): DashboardStats {
		return {
			totalSessions: 0,
			activeProjects: 0,
			todaySessionTime: 0,
			totalToolUses: 0,
			avgSessionDuration: 0,
			topTools: [],
			sessionsTrend: 0,
			durationTrend: 0,
			messagesTrend: 0,
			recentSessions: [],
			activityHeatmap: []
		};
	}

	// Dashboard data - will be loaded from API
	let stats = $state<DashboardStats>(createEmptyStats());
	let analytics = $state<Analytics>(createEmptyAnalytics());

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

	// Generate sparkline data from analytics (last 8 days)
	const sparklines = $derived.by(() => {
		const byDate = analytics.by_date.slice(-8);
		const projectCount = Object.keys(analytics.by_project).length;

		return {
			totalSessions: byDate.map(d => d.session_count),
			activeProjects: byDate.map(() => projectCount),
			todaySessions: byDate.map(d => d.session_count),
			avgDuration: byDate.map(d => d.total_duration_ms > 0 ? Math.floor(d.total_duration_ms / d.session_count / 60000) : 0)
		};
	});

	// Responsive heatmap days (per ui-designer's recommendation)
	let windowWidth = $state(1440); // Default for SSR
	const heatmapDays = $derived(windowWidth >= 1440 ? 90 : 30);
	const filteredHeatmap = $derived(stats.activityHeatmap.slice(-heatmapDays));

	// Recent Activity - Convert HistoryEntry to Activity format
	type ActivityType = 'session' | 'task' | 'plan' | 'index' | 'error';

	interface Activity {
		id: number;
		action: string;
		target: string;
		time: string;
		type: ActivityType;
	}

	let recentActivities = $state<Activity[]>([]);

	function formatRelativeTime(timestamp: number): string {
		const now = Date.now();
		const diff = now - timestamp;
		const minutes = Math.floor(diff / 60000);

		if (minutes < 1) return 'Just now';
		if (minutes < 60) return `${minutes} min ago`;

		const hours = Math.floor(minutes / 60);
		if (hours < 24) return `${hours} hr ago`;

		const days = Math.floor(hours / 24);
		return `${days} day${days > 1 ? 's' : ''} ago`;
	}

	function convertHistoryToActivity(entries: HistoryEntry[]): Activity[] {
		return entries.slice(0, 6).map(entry => {
			// Parse display string to extract type
			const display = entry.display.toLowerCase();
			let type: ActivityType = 'session';
			let action = entry.display;
			let target = entry.project ?? 'Unknown project';

			if (display.includes('session started') || display.includes('started session')) {
				type = 'session';
				action = 'Session started';
			} else if (display.includes('session ended') || display.includes('ended session')) {
				type = 'session';
				action = 'Session ended';
			} else if (display.includes('task')) {
				type = 'task';
			} else if (display.includes('plan')) {
				type = 'plan';
			} else if (display.includes('index')) {
				type = 'index';
			} else if (display.includes('error')) {
				type = 'error';
			}

			return {
				id: entry.id,
				action,
				target,
				time: formatRelativeTime(entry.timestamp),
				type
			};
		});
	}

	// Load analytics data and derive dashboard stats
	async function loadAnalytics() {
		if (!isTauri) {
			return;
		}

		try {
			// Get analytics for last 90 days
			const ninetyDaysAgo = Date.now() - 90 * 24 * 60 * 60 * 1000;
			const now = Date.now();

			analytics = await getAnalytics([ninetyDaysAgo, now]);

			// Derive dashboard stats from analytics
			stats = {
				totalSessions: analytics.total_sessions,
				activeProjects: Object.keys(analytics.by_project).length,
				todaySessionTime: analytics.by_date[analytics.by_date.length - 1]?.total_duration_ms || 0,
				totalToolUses: analytics.total_tool_uses,
				avgSessionDuration: analytics.avg_session_duration_ms,
				topTools: Object.entries(analytics.by_tool)
					.map(([name, stats]) => ({ name, count: stats.use_count }))
					.sort((a, b) => b.count - a.count)
					.slice(0, 10),
				sessionsTrend: calculateTrend(analytics.by_date, 'session_count'),
				durationTrend: calculateTrend(analytics.by_date, 'total_duration_ms'),
				messagesTrend: calculateTrend(analytics.by_date, 'message_count'),
				recentSessions: [],
				activityHeatmap: analytics.by_date.map(d => ({
					date: d.date,
					count: d.session_count,
					level: Math.min(4, Math.floor(d.session_count / 2)) as 0 | 1 | 2 | 3 | 4
				}))
			};
		} catch (error) {
			console.error('Failed to load analytics:', error);
			// Keep empty stats on error
		}
	}

	// Calculate trend percentage (compare last 7 days to previous 7 days)
	function calculateTrend(byDate: typeof analytics.by_date, field: 'session_count' | 'total_duration_ms' | 'message_count'): number {
		if (byDate.length < 14) return 0;

		const last7 = byDate.slice(-7).reduce((sum, d) => sum + (d[field] || 0), 0);
		const prev7 = byDate.slice(-14, -7).reduce((sum, d) => sum + (d[field] || 0), 0);

		if (prev7 === 0) return 0;
		return Math.round(((last7 - prev7) / prev7) * 100);
	}

	// Load recent sessions
	async function loadRecentSessions() {
		if (!isTauri) {
			return;
		}

		try {
			const result = await getSessions({
				limit: 10,
				sort_by: 'date',
				sort_order: 'desc'
			});

			// Update stats.recentSessions
			stats = {
				...stats,
				recentSessions: result.sessions.slice(0, 5).map(s => ({
					id: s.id,
					project: s.project_name,
					duration: s.duration_ms || 0,
					timestamp: s.started_at,
					status: s.ended_at ? 'completed' as const : 'active' as const
				}))
			};
		} catch (error) {
			console.error('Failed to load recent sessions:', error);
		}
	}

	// Load recent activity
	async function loadRecentActivity() {
		if (!isTauri) {
			return;
		}

		try {
			const history = await getHistory(20); // Get recent 20 entries
			recentActivities = convertHistoryToActivity(history);
		} catch (error) {
			console.error('Failed to load recent activity:', error);
			// Keep empty array on error
		}
	}

	onMount(() => {
		// Load all data on mount
		loadAnalytics();
		loadRecentSessions();
		loadRecentActivity();

		// Refresh data periodically
		const activityInterval = setInterval(loadRecentActivity, 30000);
		const sessionsInterval = setInterval(loadRecentSessions, 60000);

		return () => {
			clearInterval(activityInterval);
			clearInterval(sessionsInterval);
		};
	});

	// Daily Duration data (last 7 days) - convert ms to minutes
	const dailyDurationData = $derived.by(() => {
		const last7Days = analytics.by_date.slice(-7);
		return last7Days.map(d => Math.floor(d.total_duration_ms / 60000)); // ms to minutes
	});

	const dailyDurationLabels = $derived.by(() => {
		const last7Days = analytics.by_date.slice(-7);
		return last7Days.map(d => {
			const date = new Date(d.date);
			const days = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
			return days[date.getDay()] || 'Mon';
		});
	});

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
	<title>Dashboard - Prism</title>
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
			icon="messageSquare"
			iconColor="prism-purple"
			change="+{Math.floor(stats.totalSessions * stats.sessionsTrend / 100)} ({stats.sessionsTrend}%)"
			changeType="positive"
			subtitle="from last week"
			sparkline={sparklines.totalSessions}
		/>
		<KPICard
			title="Active Projects"
			value={stats.activeProjects}
			icon="folderOpen"
			iconColor="prism-blue"
			change="+2"
			changeType="positive"
			subtitle="newly added"
			sparkline={sparklines.activeProjects}
		/>
		<KPICard
			title="Today's Sessions"
			value={todaySessions}
			icon="activity"
			iconColor="prism-emerald"
			change="+2"
			changeType="positive"
			subtitle="since midnight"
			sparkline={sparklines.todaySessions}
		/>
		<KPICard
			title="Avg Session Duration"
			value={formatDuration(stats.avgSessionDuration)}
			icon="clock"
			iconColor="prism-peach"
			change="-10m"
			changeType="negative"
			subtitle="vs. last week"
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
				color="rgb(71, 150, 227)"
				height={200}
				showGrid={true}
				showDots={false}
			/>
		</div>

		<!-- Quick Insights Panel -->
		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-4 flex items-center gap-2">
				<Zap class="h-5 w-5 text-prism-peach" />
				<h2 class="text-lg font-semibold">Quick Insights</h2>
			</div>
			<div class="space-y-3">
				{#each insights.slice(0, 3) as insight}
					{@const Icon = insight.type === 'warning' ? AlertCircle : insight.type === 'tip' ? Lightbulb : Zap}
					{@const iconColor = insight.type === 'warning' ? 'text-prism-peach' : insight.type === 'tip' ? 'text-prism-blue' : 'text-prism-emerald'}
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
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
		<!-- Activity Heatmap -->
		<div class="rounded-lg border border-border bg-card p-6 lg:col-span-2">
			<div class="mb-4 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Activity Heatmap</h2>
				<a href="/analytics" class="text-sm text-primary hover:underline">View full history →</a>
			</div>
			<ActivityHeatmap data={filteredHeatmap} />
			<div class="mt-2 text-center text-xs text-muted-foreground">
				{heatmapDays} days
			</div>
		</div>

		<!-- Recent Activity Timeline -->
		<div class="rounded-lg border border-border bg-card p-6">
			<div class="mb-3 flex items-center justify-between">
				<h2 class="text-lg font-semibold">Recent Activity</h2>
				<Zap class="h-4 w-4 text-muted-foreground" />
			</div>
			<RecentActivity activities={recentActivities} />
		</div>
	</div>

	<!-- Recent Sessions Row -->
	<div class="rounded-lg border border-border bg-card p-6">
		<div class="mb-4 flex items-center justify-between">
			<h2 class="text-lg font-semibold">Recent Sessions</h2>
			<a href="/sessions" class="text-sm text-primary hover:underline">View All →</a>
		</div>
		<RecentSessionsList sessions={stats.recentSessions} totalCount={stats.totalSessions} />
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

		<!-- Daily Duration Chart -->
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
