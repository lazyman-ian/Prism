/**
 * Color utilities for project visualization
 */

/**
 * Generate consistent colors for project names using hashing
 */
export function generateProjectColor(projectName: string): string {
  // Simple hash function
  let hash = 0;
  for (let i = 0; i < projectName.length; i++) {
    hash = projectName.charCodeAt(i) + ((hash << 5) - hash);
    hash = hash & hash; // Convert to 32bit integer
  }

  // Color palette (from chart colors in design system)
  const colors = [
    "#8b5cf6", // violet-500
    "#06b6d4", // cyan-500
    "#10b981", // emerald-500
    "#f59e0b", // amber-500
    "#ef4444", // red-500
    "#ec4899", // pink-500
    "#6366f1", // indigo-500
    "#14b8a6", // teal-500
    "#f97316", // orange-500
    "#84cc16", // lime-500
  ];

  const index = Math.abs(hash) % colors.length;
  return colors[index]!;
}

/**
 * Generate project color map from session list
 */
export function generateProjectColorMap(
  sessions: Array<{ project_name: string }>,
): Map<string, string> {
  const colorMap = new Map<string, string>();
  const projectNames = new Set(sessions.map((s) => s.project_name));

  projectNames.forEach((name) => {
    colorMap.set(name, generateProjectColor(name));
  });

  return colorMap;
}
