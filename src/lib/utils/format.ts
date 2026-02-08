/**
 * Shared formatting utilities
 * Used across multiple components to maintain DRY principles
 */

/**
 * Format duration in milliseconds to human-readable string
 * @example formatDuration(3661000) => "1h 1m 1s"
 * @example formatDuration(65000) => "1m 5s"
 * @example formatDuration(null) => "Active"
 */
export function formatDuration(ms: number | null): string {
  if (!ms) return "Active";

  const hours = Math.floor(ms / (60 * 60 * 1000));
  const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));
  const seconds = Math.floor((ms % (60 * 1000)) / 1000);

  if (hours > 0) {
    return minutes > 0
      ? `${hours}h ${minutes}m ${seconds}s`
      : `${hours}h ${seconds}s`;
  }
  if (minutes > 0) {
    return `${minutes}m ${seconds}s`;
  }
  return `${seconds}s`;
}

/**
 * Format duration for compact display (no seconds if >1h)
 * @example formatDurationCompact(3661000) => "1h 1m"
 * @example formatDurationCompact(65000) => "1m 5s"
 */
export function formatDurationCompact(ms: number | null): string {
  if (!ms) return "0m";

  const hours = Math.floor(ms / (60 * 60 * 1000));
  const minutes = Math.floor((ms % (60 * 60 * 1000)) / (60 * 1000));

  if (hours > 0) return `${hours}h ${minutes}m`;
  return `${minutes}m`;
}

/**
 * Format timestamp to HH:MM:SS time string
 * @example formatTime(1704672000000) => "14:30:45"
 */
export function formatTime(timestamp: number): string {
  const date = new Date(timestamp);
  return date.toLocaleTimeString("en-US", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

/**
 * Format timestamp to full date and time
 * @example formatDateTime(1704672000000) => "Jan 7, 2024, 2:30 PM"
 */
export function formatDateTime(timestamp: number): string {
  const date = new Date(timestamp);
  return date.toLocaleString("en-US", {
    month: "short",
    day: "numeric",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

/**
 * Format timestamp to relative date string
 * @example formatDate(now - 86400000) => "Yesterday"
 * @example formatDate(now - 172800000) => "2d ago"
 * @example formatDate(now - 604800000) => "Jan 1"
 */
export function formatRelativeDate(timestamp: number): string {
  const date = new Date(timestamp);
  const now = new Date();
  const diff = now.getTime() - date.getTime();
  const days = Math.floor(diff / (24 * 60 * 60 * 1000));

  if (days === 0) return "Today";
  if (days === 1) return "Yesterday";
  if (days < 7) return `${days}d ago`;

  return date.toLocaleDateString("en-US", { month: "short", day: "numeric" });
}

/**
 * Format tool execution duration (ms or seconds)
 * @example formatToolDuration(1500) => "1.50s"
 * @example formatToolDuration(50) => "50ms"
 * @example formatToolDuration(null) => "N/A"
 */
export function formatToolDuration(ms: number | null): string {
  if (!ms) return "N/A";
  if (ms < 1000) return `${ms}ms`;
  return `${(ms / 1000).toFixed(2)}s`;
}
