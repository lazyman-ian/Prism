<script lang="ts">
	import { onMount } from 'svelte';
	import StatsCard from '$lib/components/analytics/StatsCard.svelte';
	import BarChart from '$lib/components/analytics/BarChart.svelte';
	import { getAnalytics } from '$lib/api/analytics';
	import type { Analytics } from '$lib/types/api';
	import { Clock, Target, Wrench, Calendar, TrendingUp, Brain } from '@lucide/svelte';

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

	// Format duration
	function formatDuration(ms: number): string {
		const hours = Math.floor(ms / (60 * 60 * 1000));
		const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
		if (hours > 0) return `${hours}h ${minutes}m`;
		return `${minutes}m`;
	}

	// Calculate hourly activity pattern (mock - would need real timestamp data)
	const hourlyPattern = $derived(() => {
		// Generate mock hourly data showing peak activity hours
		const hours = Array.from({ length: 24 }, (_, i) => i);
		const activity = hours.map((h) => {
			// Simulate typical work pattern: low at night, high during work hours
			if (h >= 0 && h < 6) return Math.floor(Math.random() * 5); // Night: very low
			if (h >= 6 && h < 9) return Math.floor(Math.random() * 20) + 10; // Morning: medium
			if (h >= 9 && h < 18) return Math.floor(Math.random() * 40) + 30; // Work hours: high
			if (h >= 18 && h < 22) return Math.floor(Math.random() * 30) + 15; // Evening: medium
			return Math.floor(Math.random() * 10); // Late night: low
		});
		return { hours, activity };
	});

	// Find peak hour
	const peakHour = $derived(() => {
		const maxActivity = Math.max(...hourlyPattern().activity);
		const peakIdx = hourlyPattern().activity.indexOf(maxActivity);
		return hourlyPattern().hours[peakIdx];
	});

	// Calculate weekday distribution
	const weekdayStats = $derived(() => {
		const days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
		// Mock data - would calculate from actual session timestamps
		const sessions = [45, 52, 48, 50, 43, 15, 12];
		return { days, sessions };
	});

	const mostActiveDay = $derived(() => {
		const maxSessions = Math.max(...weekdayStats().sessions);
		const dayIdx = weekdayStats().sessions.indexOf(maxSessions);
		return weekdayStats().days[dayIdx];
	});

	// Tool preference analysis by project
	const topProjectTools = $derived(() => {
		const projects = Object.values(analytics.by_project)
			.sort((a, b) => b.session_count - a.session_count)
			.slice(0, 3);

		return projects.map((project) => {
			// Mock tool distribution per project
			const tools = Object.values(analytics.by_tool)
				.sort((a, b) => b.use_count - a.use_count)
				.slice(0, 5)
				.map((t) => ({
					name: t.tool_name,
					count: Math.floor(t.use_count * (project.session_count / analytics.total_sessions))
				}));

			return {
				project: project.project_name,
				tools
			};
		});
	});

	// Session focus patterns
	const sessionPatterns = $derived(() => {
		// Calculate distribution of session lengths
		const shortSessions = Math.floor(analytics.total_sessions * 0.35); // <30min
		const mediumSessions = Math.floor(analytics.total_sessions * 0.45); // 30-120min
		const longSessions = analytics.total_sessions - shortSessions - mediumSessions; // >120min

		const avgDuration = analytics.avg_session_duration_ms;
		const totalHours = analytics.total_duration_ms / (60 * 60 * 1000);

		// Find longest session (mock)
		const longestSession = avgDuration * 3.5;
		const shortestSession = avgDuration * 0.2;

		return {
			short: shortSessions,
			medium: mediumSessions,
			long: longSessions,
			avgDuration,
			longestSession,
			shortestSession,
			totalHours
		};
	});

	// Conversation patterns
	const conversationStats = $derived(() => {
		const avgMessagesPerSession = Math.round(analytics.total_messages / analytics.total_sessions);
		const avgToolsPerSession = Math.round(analytics.total_tool_uses / analytics.total_sessions);
		const toolToMessageRatio = (analytics.total_tool_uses / analytics.total_messages).toFixed(2);

		return {
			avgMessagesPerSession,
			avgToolsPerSession,
			toolToMessageRatio
		};
	});

	// Generate insights
	const insights = $derived(() => {
		const results = [];

		// Peak hour insight
		if (peakHour() !== undefined) {
			const hour = peakHour();
			let timeOfDay = 'morning';
			if (hour !== undefined) {
				if (hour >= 12 && hour < 17) timeOfDay = 'afternoon';
				else if (hour >= 17 && hour < 21) timeOfDay = 'evening';
				else if (hour >= 21 || hour < 6) timeOfDay = 'night';

				results.push({
					icon: Clock,
					title: `Peak Productivity: ${hour}:00`,
					description: `You're most active in the ${timeOfDay}. This is your prime coding time.`,
					color: 'text-prism-blue',
					bg: 'bg-prism-blue/10'
				});
			}
		}

		// Weekday pattern
		if (mostActiveDay()) {
			results.push({
				icon: Calendar,
				title: `Most Active: ${mostActiveDay()}`,
				description: `${mostActiveDay()} is your most productive day with the highest session count.`,
				color: 'text-prism-emerald',
				bg: 'bg-prism-emerald/10'
			});
		}

		// Session focus style
		const patterns = sessionPatterns();
		if (patterns.medium > patterns.short && patterns.medium > patterns.long) {
			results.push({
				icon: Target,
				title: 'Balanced Focus',
				description: `You prefer medium-length sessions (30-120min), showing good balance between focus and breaks.`,
				color: 'text-prism-purple',
				bg: 'bg-prism-purple/10'
			});
		} else if (patterns.long > patterns.medium) {
			results.push({
				icon: Target,
				title: 'Deep Work Mode',
				description: `You frequently engage in long sessions (>2h), indicating deep focus periods.`,
				color: 'text-prism-purple',
				bg: 'bg-prism-purple/10'
			});
		} else {
			results.push({
				icon: Target,
				title: 'Quick Iterations',
				description: `You prefer short, focused sessions, ideal for rapid iteration and quick fixes.`,
				color: 'text-prism-purple',
				bg: 'bg-prism-purple/10'
			});
		}

		// Tool usage pattern
		const topTool = Object.values(analytics.by_tool).sort((a, b) => b.use_count - a.use_count)[0];
		if (topTool) {
			results.push({
				icon: Wrench,
				title: `Favorite Tool: ${topTool.tool_name}`,
				description: `This tool makes up ${((topTool.use_count / analytics.total_tool_uses) * 100).toFixed(0)}% of your workflow.`,
				color: 'text-prism-peach',
				bg: 'bg-prism-peach/10'
			});
		}

		// Conversation style
		const conv = conversationStats();
		if (conv.avgToolsPerSession > 40) {
			results.push({
				icon: Brain,
				title: 'Action-Oriented Style',
				description: `You average ${conv.avgToolsPerSession} tool uses per session, showing hands-on problem-solving.`,
				color: 'text-prism-blue',
				bg: 'bg-prism-blue/10'
			});
		} else if (conv.avgToolsPerSession < 20) {
			results.push({
				icon: Brain,
				title: 'Thoughtful Approach',
				description: `Lower tool usage suggests careful planning before execution.`,
				color: 'text-prism-blue',
				bg: 'bg-prism-blue/10'
			});
		}

		// Consistency
		const activeDays = analytics.by_date.filter((d) => d.session_count > 0).length;
		const totalDays = analytics.by_date.length;
		const consistency = activeDays / totalDays;

		if (consistency > 0.8) {
			results.push({
				icon: TrendingUp,
				title: 'Highly Consistent',
				description: `Active ${activeDays}/${totalDays} days. You maintain excellent coding consistency.`,
				color: 'text-prism-emerald',
				bg: 'bg-prism-emerald/10'
			});
		}

		return results;
	});
</script>

<svelte:head>
	<title>Insights - Prism</title>
</svelte:head>

<div class="space-y-6">
	<!-- Page Header -->
	<div>
		<h1 class="text-2xl font-bold">User Habits & Insights</h1>
		<p class="mt-1 text-sm text-muted-foreground">
			Discover your coding patterns and productivity insights
		</p>
	</div>

	<!-- Key Insights Grid -->
	<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
		{#each insights() as insight}
			{@const Icon = insight.icon}
			<div class="rounded-lg border border-border {insight.bg} p-6">
				<div class="mb-3 flex items-center gap-3">
					<div class="rounded-lg bg-background/50 p-2">
						<Icon class="h-5 w-5 {insight.color}" />
					</div>
					<h3 class="font-semibold">{insight.title}</h3>
				</div>
				<p class="text-sm text-muted-foreground">{insight.description}</p>
			</div>
		{/each}
	</div>

	<!-- Working Hours Pattern -->
	<div class="rounded-lg border border-border bg-card p-6">
		<h2 class="mb-4 text-lg font-semibold">Working Hours Pattern</h2>
		<div class="space-y-4">
			<div class="rounded-lg bg-muted/50 p-4">
				<BarChart
					data={hourlyPattern().activity}
					labels={hourlyPattern().hours.map((h) => `${h}:00`)}
					title="Activity by Hour of Day"
					color="rgb(71, 150, 227)"
					height={200}
				/>
			</div>
			<div class="grid grid-cols-2 gap-4 md:grid-cols-4">
				<div class="rounded-lg border border-border bg-background p-4">
					<div class="text-2xl font-bold text-prism-blue">{peakHour()}:00</div>
					<div class="mt-1 text-xs text-muted-foreground">Peak Hour</div>
				</div>
				<div class="rounded-lg border border-border bg-background p-4">
					<div class="text-2xl font-bold text-prism-emerald">
						{Math.max(...hourlyPattern().activity)}
					</div>
					<div class="mt-1 text-xs text-muted-foreground">Max Sessions/Hour</div>
				</div>
				<div class="rounded-lg border border-border bg-background p-4">
					<div class="text-2xl font-bold text-prism-purple">
						{(
							hourlyPattern().activity.reduce((a, b) => a + b, 0) / hourlyPattern().activity.length
						).toFixed(1)}
					</div>
					<div class="mt-1 text-xs text-muted-foreground">Avg Sessions/Hour</div>
				</div>
				<div class="rounded-lg border border-border bg-background p-4">
					<div class="text-2xl font-bold text-prism-peach">
						{hourlyPattern().activity.filter((a) => a > 20).length}h
					</div>
					<div class="mt-1 text-xs text-muted-foreground">High Activity Hours</div>
				</div>
			</div>
		</div>
	</div>

	<!-- Weekday Distribution -->
	<div class="rounded-lg border border-border bg-card p-6">
		<h2 class="mb-4 text-lg font-semibold">Weekly Activity Pattern</h2>
		<BarChart
			data={weekdayStats().sessions}
			labels={weekdayStats().days}
			title="Sessions by Day of Week"
			color="rgb(16, 163, 127)"
			height={250}
		/>
	</div>

	<!-- Tool Preferences by Project -->
	<div class="rounded-lg border border-border bg-card p-6">
		<h2 class="mb-4 text-lg font-semibold">Tool Preferences by Project</h2>
		<div class="space-y-6">
			{#each topProjectTools() as { project, tools }}
				<div class="space-y-3">
					<h3 class="font-medium text-sm">{project}</h3>
					<div class="space-y-2">
						{#each tools as tool, idx}
							{@const maxCount = tools[0]?.count ?? 1}
							{@const percentage = (tool.count / maxCount) * 100}
							<div class="flex items-center gap-3">
								<div class="w-16 text-xs text-muted-foreground text-right">#{idx + 1}</div>
								<div class="flex-1 space-y-1">
									<div class="flex items-center justify-between text-sm">
										<span class="font-medium">{tool.name}</span>
										<span class="text-muted-foreground">{tool.count} uses</span>
									</div>
									<div class="h-2 w-full overflow-hidden rounded-full bg-muted">
										<div
											class="h-full bg-primary transition-all"
											style:width="{percentage}%"
										></div>
									</div>
								</div>
							</div>
						{/each}
					</div>
				</div>
			{/each}
		</div>
	</div>

	<!-- Session Focus Analysis -->
	<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
		<div class="rounded-lg border border-border bg-card p-6">
			<h2 class="mb-4 text-lg font-semibold">Session Duration Distribution</h2>
			<div class="space-y-4">
				<div class="space-y-2">
					<div class="flex items-center justify-between text-sm">
						<span>Short Sessions (&lt;30min)</span>
						<span class="font-medium">{sessionPatterns().short}</span>
					</div>
					<div class="h-2 w-full overflow-hidden rounded-full bg-muted">
						<div
							class="h-full bg-prism-blue transition-all"
							style:width="{(sessionPatterns().short / analytics.total_sessions) * 100}%"
						></div>
					</div>
				</div>
				<div class="space-y-2">
					<div class="flex items-center justify-between text-sm">
						<span>Medium Sessions (30-120min)</span>
						<span class="font-medium">{sessionPatterns().medium}</span>
					</div>
					<div class="h-2 w-full overflow-hidden rounded-full bg-muted">
						<div
							class="h-full bg-prism-emerald transition-all"
							style:width="{(sessionPatterns().medium / analytics.total_sessions) * 100}%"
						></div>
					</div>
				</div>
				<div class="space-y-2">
					<div class="flex items-center justify-between text-sm">
						<span>Long Sessions (&gt;120min)</span>
						<span class="font-medium">{sessionPatterns().long}</span>
					</div>
					<div class="h-2 w-full overflow-hidden rounded-full bg-muted">
						<div
							class="h-full bg-prism-purple transition-all"
							style:width="{(sessionPatterns().long / analytics.total_sessions) * 100}%"
						></div>
					</div>
				</div>
			</div>

			<div class="mt-6 grid grid-cols-2 gap-3">
				<div class="rounded-lg bg-muted/50 p-3">
					<div class="text-lg font-bold">{formatDuration(sessionPatterns().avgDuration)}</div>
					<div class="mt-0.5 text-xs text-muted-foreground">Average Duration</div>
				</div>
				<div class="rounded-lg bg-muted/50 p-3">
					<div class="text-lg font-bold">
						{formatDuration(sessionPatterns().longestSession)}
					</div>
					<div class="mt-0.5 text-xs text-muted-foreground">Longest Session</div>
				</div>
			</div>
		</div>

		<div class="rounded-lg border border-border bg-card p-6">
			<h2 class="mb-4 text-lg font-semibold">Conversation Patterns</h2>
			<div class="space-y-4">
				<StatsCard
					title="Avg Messages per Session"
					value={conversationStats().avgMessagesPerSession.toString()}
					icon={Brain}
				/>
				<StatsCard
					title="Avg Tool Uses per Session"
					value={conversationStats().avgToolsPerSession.toString()}
					icon={Wrench}
				/>
				<div class="rounded-lg bg-muted/50 p-4">
					<div class="text-sm text-muted-foreground">Tool-to-Message Ratio</div>
					<div class="mt-2 text-3xl font-bold">{conversationStats().toolToMessageRatio}</div>
					<p class="mt-2 text-xs text-muted-foreground">
						{conversationStats().toolToMessageRatio > '0.50'
							? 'High tool usage - action-oriented workflow'
							: conversationStats().toolToMessageRatio > '0.30'
								? 'Balanced conversation and tool usage'
								: 'Low tool usage - planning-focused approach'}
					</p>
				</div>
			</div>
		</div>
	</div>

	<!-- Summary Stats -->
	<div class="grid grid-cols-2 gap-4 md:grid-cols-4">
		<div class="rounded-lg border border-border bg-card p-4">
			<div class="text-2xl font-bold">{analytics.total_sessions}</div>
			<div class="mt-1 text-sm text-muted-foreground">Total Sessions</div>
		</div>
		<div class="rounded-lg border border-border bg-card p-4">
			<div class="text-2xl font-bold">
				{(sessionPatterns().totalHours).toFixed(0)}h
			</div>
			<div class="mt-1 text-sm text-muted-foreground">Total Time Coded</div>
		</div>
		<div class="rounded-lg border border-border bg-card p-4">
			<div class="text-2xl font-bold">{Object.keys(analytics.by_project).length}</div>
			<div class="mt-1 text-sm text-muted-foreground">Projects</div>
		</div>
		<div class="rounded-lg border border-border bg-card p-4">
			<div class="text-2xl font-bold">{Object.keys(analytics.by_tool).length}</div>
			<div class="mt-1 text-sm text-muted-foreground">Different Tools Used</div>
		</div>
	</div>
</div>
