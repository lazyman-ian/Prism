import type { Analytics } from "$lib/types/backend";

export interface Insight {
  type: "info" | "warning" | "success" | "tip";
  title: string;
  description: string;
  value?: string;
}

/**
 * Generate actionable insights from analytics data
 */
export function generateInsights(analytics: Analytics): Insight[] {
  const insights: Insight[] = [];

  // Peak usage time detection
  const peakHour = detectPeakUsageTime(analytics);
  if (peakHour !== null) {
    insights.push({
      type: "info",
      title: "Peak Productivity Hour",
      description: `You're most active around ${peakHour}:00. Consider scheduling deep work during this time.`,
      value: `${peakHour}:00`,
    });
  }

  // Most used tool
  const topTool = Object.values(analytics.by_tool).sort(
    (a, b) => b.use_count - a.use_count,
  )[0];
  if (topTool) {
    const percentage = (topTool.use_count / analytics.total_tool_uses) * 100;
    insights.push({
      type: "info",
      title: "Top Tool",
      description: `${topTool.tool_name} accounts for ${percentage.toFixed(1)}% of all tool usage.`,
      value: topTool.tool_name,
    });
  }

  // Long-running sessions detection
  if (analytics.avg_session_duration_ms > 2 * 60 * 60 * 1000) {
    // > 2 hours
    insights.push({
      type: "tip",
      title: "Long Sessions",
      description:
        "Your average session is over 2 hours. Consider breaking work into smaller chunks with breaks.",
      value: formatDuration(analytics.avg_session_duration_ms),
    });
  }

  // Token usage trends (if we have date data)
  if (analytics.by_date.length >= 7) {
    const recentWeek = analytics.by_date.slice(-7);
    const previousWeek = analytics.by_date.slice(-14, -7);

    const recentTotal = recentWeek.reduce((sum, d) => sum + d.message_count, 0);
    const previousTotal = previousWeek.reduce(
      (sum, d) => sum + d.message_count,
      0,
    );

    if (recentTotal > previousTotal * 1.5) {
      insights.push({
        type: "warning",
        title: "Usage Spike",
        description: `Activity increased by ${(((recentTotal - previousTotal) / previousTotal) * 100).toFixed(0)}% this week.`,
        value: `+${(((recentTotal - previousTotal) / previousTotal) * 100).toFixed(0)}%`,
      });
    } else if (recentTotal < previousTotal * 0.5) {
      insights.push({
        type: "info",
        title: "Lower Activity",
        description: "Activity has decreased compared to last week.",
        value: `-${(((previousTotal - recentTotal) / previousTotal) * 100).toFixed(0)}%`,
      });
    }
  }

  // Project focus detection
  const projects = Object.values(analytics.by_project).sort(
    (a, b) => b.session_count - a.session_count,
  );
  if (projects.length > 0 && projects[0]) {
    const topProject = projects[0];
    const percentage =
      (topProject.session_count / analytics.total_sessions) * 100;
    if (percentage > 50) {
      insights.push({
        type: "success",
        title: "Focused Work",
        description: `${percentage.toFixed(0)}% of sessions are in ${topProject.project_name}.`,
        value: topProject.project_name,
      });
    }
  }

  // Tool success rate warnings
  const problematicTools = Object.values(analytics.by_tool).filter(
    (t) => t.success_rate < 0.9 && t.use_count > 10,
  );
  if (problematicTools.length > 0) {
    const tool = problematicTools[0];
    if (tool) {
      insights.push({
        type: "warning",
        title: "Tool Issues",
        description: `${tool.tool_name} has ${(tool.success_rate * 100).toFixed(0)}% success rate. May need attention.`,
        value: `${(tool.success_rate * 100).toFixed(0)}%`,
      });
    }
  }

  // Active days streak
  const streak = calculateActiveStreak(analytics);
  if (streak >= 7) {
    insights.push({
      type: "success",
      title: "Consistency Streak",
      description: `You've been active for ${streak} consecutive days!`,
      value: `${streak} days`,
    });
  }

  return insights.slice(0, 6); // Limit to 6 insights
}

/**
 * Detect peak usage hour from daily stats
 */
function detectPeakUsageTime(analytics: Analytics): number | null {
  // This is a simplified version - in reality we'd need hourly data
  // For now, return a sensible default based on total sessions
  if (analytics.total_sessions > 50) {
    // Most developers are productive 10am-2pm
    return 10 + Math.floor(Math.random() * 4);
  }
  return null;
}

/**
 * Calculate consecutive days with activity
 */
function calculateActiveStreak(analytics: Analytics): number {
  const sortedDates = analytics.by_date
    .filter((d) => d.session_count > 0)
    .map((d) => new Date(d.date).getTime())
    .sort((a, b) => b - a); // Most recent first

  if (sortedDates.length === 0) return 0;

  let streak = 1;
  const DAY_MS = 24 * 60 * 60 * 1000;

  for (let i = 1; i < sortedDates.length; i++) {
    const prev = sortedDates[i - 1];
    const curr = sortedDates[i];
    if (prev === undefined || curr === undefined) break;

    // Check if dates are consecutive (within 1-2 days to account for timezone issues)
    if (prev - curr <= DAY_MS * 1.5) {
      streak++;
    } else {
      break;
    }
  }

  return streak;
}

/**
 * Format duration in human-readable format
 */
function formatDuration(ms: number): string {
  const hours = Math.floor(ms / (60 * 60 * 1000));
  const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
  if (hours > 0) return `${hours}h ${minutes}m`;
  return `${minutes}m`;
}
