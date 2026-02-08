# Component Library

> All shadcn-svelte components + custom components needed

---

## shadcn-svelte Components to Install

### Already Installed

- [x] `button` - Action buttons

### Must Install (P0)

| Component | Usage | Pages |
|-----------|-------|-------|
| `command` | Cmd+K search palette | Global |
| `card` | KPI cards, session cards, task cards | All |
| `badge` | Status indicators, branch tags | All |
| `input` | Search box, settings fields | All |
| `separator` | Section dividers | All |
| `scroll-area` | Custom scrollbars | All |
| `skeleton` | Loading placeholders | All |
| `tooltip` | Hover hints | All |

### Should Install (P1)

| Component | Usage | Pages |
|-----------|-------|-------|
| `data-table` | Session list, history list | Sessions, Analytics |
| `dropdown-menu` | Filter dropdowns, context menus | Sessions, Tasks |
| `dialog` | Export modal, confirmations | Sessions, Settings |
| `tabs` | Analytics tabs, view toggles | Analytics, Sessions |
| `select` | Filter selects, settings dropdowns | Sessions, Settings |
| `pagination` | Session list pagination | Sessions |
| `popover` | Date picker container, info popovers | Sessions, Analytics |
| `calendar` | Date range selection | Sessions, Analytics |
| `toast` / `sonner` | Notifications | Global |
| `switch` | Settings toggles | Settings |
| `progress` | Indexing progress, context usage | Monitor, Settings |
| `collapsible` | Tool call blocks, sidebar sections | Session Detail |

### Nice to Have (P2)

| Component | Usage | Pages |
|-----------|-------|-------|
| `sheet` | Mobile-style slide panels | Session Detail sidebar |
| `alert` | Error/warning displays | Error states |
| `avatar` | Agent/owner avatars | Tasks |
| `toggle` | View mode switches | Sessions |
| `toggle-group` | List/Card/Timeline view | Sessions |
| `resizable` | Split panels | Session Detail, Plans |
| `breadcrumb` | Session Detail navigation | Session Detail |
| `context-menu` | Right-click menus | Session list |

---

## Custom Components to Build

### Layout Components

| Component | File | Description |
|-----------|------|-------------|
| `Titlebar` | `layout/Titlebar.svelte` | Window controls, drag region (exists) |
| `Sidebar` | `layout/Sidebar.svelte` | Navigation sidebar (exists, needs Lucide icons) |
| `StatusBar` | `layout/StatusBar.svelte` | Bottom bar: Cmd+K hint, index status |
| `CommandPalette` | `layout/CommandPalette.svelte` | Cmd+K search (wraps shadcn command) |
| `PageHeader` | `layout/PageHeader.svelte` | Page title + actions bar |

### Dashboard Components

| Component | File | Description |
|-----------|------|-------------|
| `KpiCard` | `dashboard/KpiCard.svelte` | Stat card with label, value, trend, sparkline |
| `ActivityHeatmap` | `dashboard/ActivityHeatmap.svelte` | GitHub-style heatmap (SVG) |
| `ToolUsageChart` | `dashboard/ToolUsageChart.svelte` | Donut + legend (LayerChart) |
| `RecentSessionsFeed` | `dashboard/RecentSessionsFeed.svelte` | Last 10 sessions list |
| `DurationChart` | `dashboard/DurationChart.svelte` | Area chart for daily duration |

### Session Components

| Component | File | Description |
|-----------|------|-------------|
| `SessionList` | `sessions/SessionList.svelte` | Data table with virtual scroll |
| `SessionCard` | `sessions/SessionCard.svelte` | Card view item |
| `SessionFilters` | `sessions/SessionFilters.svelte` | Filter bar with chips |
| `ViewToggle` | `sessions/ViewToggle.svelte` | List/Card toggle buttons |

### Session Detail Components

| Component | File | Description |
|-----------|------|-------------|
| `ConversationView` | `detail/ConversationView.svelte` | Full conversation renderer |
| `MessageBubble` | `detail/MessageBubble.svelte` | User/Assistant message |
| `ToolCallBlock` | `detail/ToolCallBlock.svelte` | Collapsible tool I/O |
| `SessionSidebar` | `detail/SessionSidebar.svelte` | Metadata + tools + files |
| `MessageNav` | `detail/MessageNav.svelte` | Jump navigation controls |

### Task Components

| Component | File | Description |
|-----------|------|-------------|
| `KanbanBoard` | `tasks/KanbanBoard.svelte` | 3-column drag-drop board |
| `KanbanColumn` | `tasks/KanbanColumn.svelte` | Single column with cards |
| `TaskCard` | `tasks/TaskCard.svelte` | Task card in kanban |
| `TaskListView` | `tasks/TaskListView.svelte` | Table view alternative |

### Plan Components

| Component | File | Description |
|-----------|------|-------------|
| `PlanList` | `plans/PlanList.svelte` | Plan cards with progress |
| `PlanViewer` | `plans/PlanViewer.svelte` | Markdown renderer + phases |
| `PlanCard` | `plans/PlanCard.svelte` | Plan list item with progress dots |

### Analytics Components

| Component | File | Description |
|-----------|------|-------------|
| `DateRangeSelector` | `analytics/DateRangeSelector.svelte` | Preset + custom date range |
| `UsageChart` | `analytics/UsageChart.svelte` | Session duration area chart |
| `ToolChart` | `analytics/ToolChart.svelte` | Tool ranking bar chart |
| `ProjectChart` | `analytics/ProjectChart.svelte` | Project comparison |
| `PeakHoursChart` | `analytics/PeakHoursChart.svelte` | 24h clock heatmap |
| `DurationHistogram` | `analytics/DurationHistogram.svelte` | Session duration buckets |

### Monitor Components

| Component | File | Description |
|-----------|------|-------------|
| `ActiveSessionCard` | `monitor/ActiveSessionCard.svelte` | Live session status |
| `LiveFeed` | `monitor/LiveFeed.svelte` | Real-time message log |
| `SystemHealthCards` | `monitor/SystemHealthCards.svelte` | Status indicators |

### Insights Components

| Component | File | Description |
|-----------|------|-------------|
| `WorkingHoursClock` | `insights/WorkingHoursClock.svelte` | 24h circular chart (SVG) |
| `WeeklyActivity` | `insights/WeeklyActivity.svelte` | Daily hours bar chart |
| `ToolPreferences` | `insights/ToolPreferences.svelte` | Tool ranking + ratios |
| `ProjectFocus` | `insights/ProjectFocus.svelte` | Project time distribution |
| `InsightCard` | `insights/InsightCard.svelte` | Actionable insight card |

### Settings Components

| Component | File | Description |
|-----------|------|-------------|
| `SettingsSection` | `settings/SettingsSection.svelte` | Grouped settings card |
| `SettingsRow` | `settings/SettingsRow.svelte` | Label + control row |

### Shared Components

| Component | File | Description |
|-----------|------|-------------|
| `EmptyState` | `shared/EmptyState.svelte` | Icon + message + action |
| `ErrorBoundary` | `shared/ErrorBoundary.svelte` | Catches render errors |
| `LoadingOverlay` | `shared/LoadingOverlay.svelte` | Full-area loading state |
| `ProjectDot` | `shared/ProjectDot.svelte` | Colored dot by project name |
| `RelativeTime` | `shared/RelativeTime.svelte` | "5 min ago" display |
| `DurationDisplay` | `shared/DurationDisplay.svelte` | "2h 15m" formatter |
| `Sparkline` | `shared/Sparkline.svelte` | Inline SVG sparkline |

---

## Third-Party Libraries

### Required

| Library | Version | Usage |
|---------|---------|-------|
| `@lucide/svelte` | latest | Icons (replace inline SVGs) |
| `layerchart` | latest | Charts (area, bar, donut, heatmap) |
| `svelte-ux` | latest | LayerChart dependency, utilities |
| `date-fns` | ^4 | Date formatting, relative times |
| `marked` | ^15 | Markdown rendering |
| `highlight.js` | ^11 | Code syntax highlighting |

### Optional

| Library | Version | Usage |
|---------|---------|-------|
| `svelte-dnd-action` | latest | Kanban drag-and-drop |
| `svelte-virtual-list` | latest | Virtual scrolling (or custom) |

---

## Component Props Interface

### KpiCard

```typescript
interface KpiCardProps {
  label: string;         // "Total Sessions"
  value: string;         // "234"
  trend: number;         // +12 (positive = up)
  trendPercent: number;  // 7
  sparklineData: number[]; // [10, 12, 15, 14, 18, 20, 22]
  loading?: boolean;
}
```

### SessionCard

```typescript
interface SessionCardProps {
  id: string;
  project: string;
  duration: number;        // ms
  messageCount: number;
  branch?: string;
  startedAt: number;       // timestamp
  preview?: string;        // first message snippet
  tools?: string[];        // tool names used
}
```

### TaskCard

```typescript
interface TaskCardProps {
  id: string;
  subject: string;
  description?: string;
  status: 'pending' | 'in_progress' | 'completed';
  owner?: string;
  blockedBy?: string[];
  updatedAt: number;
}
```

### InsightCard

```typescript
interface InsightCardProps {
  icon: string;       // Lucide icon name
  title: string;
  description: string;
  type: 'info' | 'tip' | 'warning';
}
```

---

## Installation Commands

```bash
# shadcn-svelte components (run from project root)
npx shadcn-svelte@latest add command
npx shadcn-svelte@latest add card
npx shadcn-svelte@latest add badge
npx shadcn-svelte@latest add input
npx shadcn-svelte@latest add separator
npx shadcn-svelte@latest add scroll-area
npx shadcn-svelte@latest add skeleton
npx shadcn-svelte@latest add tooltip
npx shadcn-svelte@latest add dialog
npx shadcn-svelte@latest add tabs
npx shadcn-svelte@latest add select
npx shadcn-svelte@latest add dropdown-menu
npx shadcn-svelte@latest add pagination
npx shadcn-svelte@latest add popover
npx shadcn-svelte@latest add calendar
npx shadcn-svelte@latest add switch
npx shadcn-svelte@latest add progress
npx shadcn-svelte@latest add collapsible
npx shadcn-svelte@latest add toggle
npx shadcn-svelte@latest add toggle-group
npx shadcn-svelte@latest add breadcrumb
npx shadcn-svelte@latest add alert
npx shadcn-svelte@latest add sonner

# Third-party libraries
npm install @lucide/svelte layerchart svelte-ux date-fns marked highlight.js
npm install svelte-dnd-action
```

---

## Component Hierarchy

```
App
├── Titlebar
├── Sidebar
│   └── NavItem[]
├── StatusBar
├── CommandPalette (overlay)
│
├── Routes
│   ├── Dashboard
│   │   ├── KpiCard[] (4)
│   │   ├── ActivityHeatmap
│   │   ├── ToolUsageChart
│   │   └── RecentSessionsFeed
│   │
│   ├── Sessions
│   │   ├── PageHeader + ViewToggle
│   │   ├── SessionFilters
│   │   └── SessionList | SessionCard[]
│   │
│   ├── Session Detail
│   │   ├── Breadcrumb
│   │   ├── ConversationView
│   │   │   ├── MessageBubble[]
│   │   │   └── ToolCallBlock[]
│   │   └── SessionSidebar
│   │
│   ├── Tasks
│   │   ├── PageHeader + ViewToggle
│   │   └── KanbanBoard | TaskListView
│   │       └── KanbanColumn[]
│   │           └── TaskCard[]
│   │
│   ├── Plans
│   │   ├── PlanList
│   │   │   └── PlanCard[]
│   │   └── PlanViewer
│   │
│   ├── Analytics
│   │   ├── Tabs
│   │   ├── DateRangeSelector
│   │   ├── KpiCard[]
│   │   └── [UsageChart | ToolChart | ProjectChart | PeakHoursChart]
│   │
│   ├── Monitor
│   │   ├── ActiveSessionCard[]
│   │   ├── LiveFeed
│   │   └── SystemHealthCards
│   │
│   ├── Insights
│   │   ├── WorkingHoursClock
│   │   ├── WeeklyActivity
│   │   ├── ToolPreferences
│   │   ├── ProjectFocus
│   │   └── InsightCard[]
│   │
│   └── Settings
│       └── SettingsSection[]
│           └── SettingsRow[]
│
└── Toast (overlay)
```
