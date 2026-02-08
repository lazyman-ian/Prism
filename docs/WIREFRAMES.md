# Wireframes

> All 8 pages + shared components

---

## Shared: App Shell

```
┌──────────────────────────────────────────────────────────────────┐
│ [drag region]  AI Dev Studio                   [_] [□] [×]        │ Titlebar 48px
├────────────┬─────────────────────────────────────────────────────┤
│            │                                                     │
│  ≡ Nav     │                                                     │
│            │                                                     │
│ ⊞ Dash     │           Main Content Area                         │
│ 💬 Sessions │           (page-specific)                           │
│ ☑ Tasks    │                                                     │
│ 📄 Plans   │                                                     │
│ 📊 Analytics│                                                    │
│ ⚡ Monitor  │                                                    │
│ 💡 Insights │                                                    │
│ ⚙ Settings │                                                     │
│            │                                                     │
│            │                                                     │
│            │                                                     │
│  [v0.1.0]  │                                                     │
├────────────┴─────────────────────────────────────────────────────┤
│  ⌘K Search anywhere...                          Status: Indexed  │ Status bar 28px
└──────────────────────────────────────────────────────────────────┘
```

**Sidebar specs:**
- Width: 240px expanded / 64px collapsed
- Icons: 20x20 Lucide, left-aligned
- Active: Cyan left-border 2px + bg-elevated
- Footer: App version, index status

**Status Bar:**
- Left: Cmd+K search hint
- Right: Index status, session count

**Command Palette (Cmd+K) — Scope Distinction:**
- Quick jump: shows 5 recent sessions + top 5 search results (max 10)
- Categories: Sessions | Pages | Commands
- Footer link: "View all X results in Session Browser →" (opens /sessions with query)
- NOT a full search tool — Session Browser (/sessions) handles advanced search with filters, sort, bulk actions

---

## Page 1: Dashboard (Home)

> **Design Rationale (ADR-005):** KPIs chosen to answer "what did I do?" and "should I
> change my workflow?" — not just vanity metrics. Recent Sessions elevated to Row 2
> because 80% of user sessions start with finding a recent conversation (Story 1.1).

```
┌──────────────────────────────────────────────────────────────────┐
│  Dashboard                                        ⌘K Search...   │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐            │
│  │ Total    │ │ Active   │ │ Today's  │ │ Avg Sess │            │
│  │ Sessions │ │ Projects │ │ Sessions │ │ Duration │            │
│  │          │ │          │ │          │ │          │            │
│  │   234    │ │    12    │ │    5     │ │  1h 20m  │            │
│  │ +12 ↑7%  │ │  +2 ↑20% │ │  +2 ↑67% │ │ -10m ↓11%│            │
│  │ ▁▂▃▅▆▇▅▆│ │ ▃▃▅▅▆▆▇▇│ │ ▂▃▅▃▆▇▅▆│ │ ▆▅▃▅▆▇▅▃│            │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘            │
│                                                                  │
│  ┌──────────────────────────┬───────────────────────────────────┐│
│  │  Activity Heatmap        │  Recent Sessions        View All →││
│  │  (90 days, by duration)  │ ──────────────────────────────── ││
│  │                          │  ● claude-session..  2h15m  5m   ││
│  │  Jan  Feb  Mar  Apr      │  ● housesigma-ios    45m    2h   ││
│  │  ░░▓░ ░▓▓░ ▓▓▓▓ ░▓▓░    │  ● dev-flow-mcp     1h30m  4h   ││
│  │  ░▓▓░ ▓▓▓▓ ░▓▓░ ▓▓▓▓    │  ● claude-plugins    20m   yday  ││
│  │  ▓▓▓▓ ░▓▓░ ▓▓░░ ░▓▓░    │  ● housesigma-and  3h10m  yday  ││
│  │  ░▓░░ ▓▓▓░ ░░▓░ ░▓▓░    │  ● dev-flow-mcp     2h40m  Jan5 ││
│  │  ▓░░░ ░▓░░ ░▓▓░ ░░░▓    │  ● housesigma-ios    55m   Jan5 ││
│  │  Mo Tu We Th Fr Sa Su    │  ● claude-plugins   1h20m  Jan4 ││
│  │                          │                                   ││
│  │  Less ░ ▒ ▓ █ More       │  Showing 8 of 234                ││
│  │  (total hours worked)    │                                   ││
│  └──────────────────────────┴───────────────────────────────────┘│
│                                                                  │
│  ┌──────────────────────────┬───────────────────────────────────┐│
│  │  Tool Usage Distribution │  Daily Duration (30 days)         ││
│  │                          │                                   ││
│  │      ┌──────┐            │  3h ┤              ╱╲             ││
│  │    ╱  Read   ╲           │     │       ╱╲   ╱  ╲           ││
│  │   │  Edit  35%│          │  2h ┤  ╱╲  ╱ ╲ ╱    ╲          ││
│  │   │  Write 20%│          │     │ ╱  ╲╱   ╲      ╲         ││
│  │    ╲  Bash  ╱            │  1h ┤╱          ╲      ╲        ││
│  │      └──────┘            │  0  ┤────────────────────────     ││
│  │                          │     Jan 8   Jan 22   Feb 5        ││
│  │  Read  ████████████ 412  │                                   ││
│  │  Edit  ████████     289  │                                   ││
│  │  Bash  ██████       198  │                                   ││
│  │  Write ████         147  │                                   ││
│  │  Grep  ███          112  │                                   ││
│  └──────────────────────────┴───────────────────────────────────┘│
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

**Layout:** Bento grid (CSS Grid)
- Row 1: 4x KPI cards, equal width, `gap: 16px`
- Row 2: 2-column (40/60 split) - Heatmap | **Recent Sessions** (elevated)
- Row 3: 2-column (40/60 split) - Tool Usage | Daily Duration chart

**KPI Card Specs:**
- Label: text-sm, muted
- Value: text-kpi (28px), bold, primary, `tabular-nums`
- Trend: text-xs, success/error color + arrow
- Sparkline: 32px height, 7-day data, area fill

**KPI Choices (ADR-005):**
| KPI | Why | User Action |
|-----|-----|-------------|
| Total Sessions | Core metric, growth indicator | - |
| Active Projects | Context-switching awareness | Reduce if too many |
| Today's Sessions | "What did I do today?" | Quick daily review |
| Avg Session Duration | Self-optimization signal | Split if too long |

**Heatmap:**
- GitHub contribution-style
- **Responsive days**: >= 1440px → 90 days (13 weeks); < 1440px → 30 days (5 weeks)
- Cell: 12x12px, border-radius 2px, gap 3px
- **Data: total_duration_ms per day** (not session count)
- Legend: Less → More (5 intensity levels, labeled "total hours worked")
- Header link: "View full history →" (navigates to Analytics page)
- No time-range switcher on Dashboard (detailed analysis lives in Analytics)

**Recent Sessions (elevated to Row 2):**
- **8-10 items** (no scroll needed for typical viewport)
- Columns: project dot + name | duration | relative time
- Hover: bg-elevated
- Click: navigate to session detail
- Footer: "Showing X of Y" + "View All →" link to Session Browser

**Tool Usage:**
- Donut chart (center: total count)
- Legend: horizontal bars with count

**Daily Duration Chart:**
- Area chart, 30-day range
- Gradient fill, smooth curves (LayerChart)

---

## Page 2: Session Browser

```
┌──────────────────────────────────────────────────────────────────┐
│  Sessions (234)                      [Search ⌘K] [≡ List] [⊞ Card]│
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Filters:  [All Projects ▾] [Date Range ▾] [Branch ▾] [Duration ▾]│
│                                                                  │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  ✦  Project           Duration  Messages  Branch     Date   ││
│  │ ─────────────────────────────────────────────────────────── ││
│  │  ●  claude-session..  2h 15m    142       main       Today  ││
│  │  ●  housesigma-ios    45m       67        feat/auth  Today  ││
│  │  ●  dev-flow-mcp      1h 30m    89        main       Today  ││
│  │  ●  claude-plugins    20m       34        fix/hook   Yest.  ││
│  │  ●  housesigma-and..  3h 10m    201       main       Yest.  ││
│  │  ●  claude-session..  1h 05m    78        feat/ui    Yest.  ││
│  │  ●  dev-flow-mcp      2h 40m    156       main       Jan 5  ││
│  │  ●  housesigma-ios    55m       45        main       Jan 5  ││
│  │  ●  claude-plugins    1h 20m    92        feat/..    Jan 4  ││
│  │  ●  housesigma-and..  40m       38        fix/..     Jan 4  ││
│  │                                                              ││
│  │  ← 1  2  3  4  5  ... 24 →                                  ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

**Card View Alternative:**
```
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│ claude-session.. │ │ housesigma-ios  │ │ dev-flow-mcp    │
│ ────────────── │ │ ────────────── │ │ ────────────── │
│ 2h 15m  142 msg │ │ 45m     67 msg  │ │ 1h 30m  89 msg  │
│ main   Today    │ │ feat/auth Today │ │ main   Today    │
│                 │ │                 │ │                 │
│ "Implement the  │ │ "Fix login flow │ │ "Add commit     │
│  session brow.."│ │  for OAuth.."   │ │  reasoning.."   │
│                 │ │                 │ │                 │
│ Read Edit Bash  │ │ Read Write Grep │ │ Edit Write Bash │
└─────────────────┘ └─────────────────┘ └─────────────────┘
```

**List View Specs:**
- Sortable columns: click header to sort
- Project dot: colored by project (consistent hash → color)
- Duration: formatted as "Xh Ym"
- Branch: Badge component (truncated if long)
- Date: Relative (Today, Yesterday, Jan 5)
- Row height: 40px
- Virtual scroll for 1000+ items

**Filters:**
- Project: Multi-select dropdown with search
- Date: Date range picker (preset: Today, 7d, 30d, Custom)
- Branch: Dropdown with recent branches
- Duration: Range slider (0-12h)
- Chips: Active filters shown as dismissible chips below bar

**View Toggles:**
- List (default): Data table
- Card: 3-column card grid
- Toggle: Icon buttons, right-aligned

---

## Page 3: Session Detail

```
┌──────────────────────────────────────────────────────────────────┐
│  ← Sessions  /  claude-session-manage  #abc123          [Export ▾]│
├──────────────────────────────────────────────────────────┬───────┤
│                                                          │ Info  │
│  ┌ Jump: [All ▾] [User ▾] [Tools ▾]  [↕ Expand All] 🔍  │───────│
│  │                                                       │Project│
│  │  ┌─ User ──────────────────────────────────────┐     │claude-│
│  │  │ Implement the session browser page with      │     │sess.. │
│  │  │ virtual scrolling and filter support          │     │       │
│  │  └──────────────────────────────────────────────┘     │Branch │
│  │                                                       │main   │
│  │  ┌─ Assistant ──────────────────────────────────┐     │       │
│  │  │ I'll implement the session browser. Let me   │     │Start  │
│  │  │ start by reading the existing components.    │     │2:30pm │
│  │  │                                              │     │       │
│  │  │  ┌─ Read ────────────────────────────────┐   │     │Duratn │
│  │  │  │ 📄 src/routes/sessions/+page.svelte   │   │     │2h 15m │
│  │  │  │   (click to expand)                    │   │     │       │
│  │  │  └────────────────────────────────────────┘   │     │Msgs   │
│  │  │                                              │     │142    │
│  │  │ Here's my plan:                              │     │       │
│  │  │                                              │     │───────│
│  │  │ 1. Create `SessionList.svelte`               │     │Tools  │
│  │  │ 2. Add virtual scrolling                     │     │───────│
│  │  │ 3. Implement filters                         │     │Read 42│
│  │  │                                              │     │Edit 28│
│  │  │ ```typescript                                │     │Bash 15│
│  │  │ export function loadSessions() {             │     │Write 8│
│  │  │   // ...                                     │     │Grep  6│
│  │  │ }                                            │     │       │
│  │  │ ```                                          │     │───────│
│  │  └──────────────────────────────────────────────┘     │Files  │
│  │                                                       │───────│
│  │  ┌─ User ──────────────────────────────────────┐     │+3 -1  │
│  │  │ Good, also add Cmd+K search integration      │     │sess.. │
│  │  └──────────────────────────────────────────────┘     │list.. │
│  │                                                       │card.. │
│  │  ...                                                  │filt.. │
│  │                                                       │       │
│  │  ── Scroll indicator: 42% ──                          │       │
│  │                                                       │       │
├──────────────────────────────────────────────────────────┴───────┤
│  Message 15 of 142                                    ⌘↑ ⌘↓ Nav │
└──────────────────────────────────────────────────────────────────┘
```

**Conversation View:**
- User messages: Right-aligned, cyan-tinted background `rgba(34,211,238,0.08)`
- Assistant messages: Left-aligned, surface background
- System messages: Center, dimmed, text-xs
- Tool calls: Collapsible block, monospace, bg-elevated
- Code blocks: Syntax highlighted (highlight.js), copy button

**Tool Call Block:**
```
Collapsed (default):
┌─ Read ──────────────────────────────────────────┐
│ 📄 src/routes/sessions/+page.svelte    [▶ Expand]│
│ Duration: 45ms  Success: ✓                       │
└──────────────────────────────────────────────────┘

Collapsed (failed — auto-expanded by Smart Expand):
┌─ Bash ─────────────────────────────────── ⚠ ────┐
│ npm test                                [▼ Close] │
│ ──────────────────────────────────────────────── │
│ FAIL  src/auth.test.ts                           │
│   ✕ should validate token (3ms)                  │
│ ──────────────────────────────────────────────── │
│ Duration: 1200ms  Success: ✗  ← red indicator    │
└──────────────────────────────────────────────────┘

Expanded (user clicked):
┌─ Read ──────────────────────────────────────────┐
│ 📄 src/routes/sessions/+page.svelte    [▼ Close] │
│ ──────────────────────────────────────────────── │
│ 1  <script lang="ts">                            │
│ 2    import { page } from '$app/stores';         │
│ 3    // ...                                      │
│ 9  </script>                                     │
│ ──────────────────────────────────────────────── │
│ Duration: 45ms  Success: ✓                       │
└──────────────────────────────────────────────────┘
```

**Tool Call Expand Behavior:**
- Default: All collapsed (conversation readability)
- "Expand All" button: Toggle all tool calls open/closed
- **Smart Expand**: Failed tool calls (success: false) auto-expand with red indicator
- Preference persisted in localStorage per user

**Info Panel (Right):**
- Width: 240px, collapsible
- Sections: Metadata, Tools summary, Files changed
- Sticky position

**Jump Navigation:**
- Dropdown filters: All messages, User only, Tool calls only
- Keyboard: Cmd+Up/Down to jump between user messages

---

## Page 4: Task Board

```
┌──────────────────────────────────────────────────────────────────┐
│  Tasks                            [Search] [≡ List] [⊞ Kanban]   │
├──────────────────────────────────────────────────────────────────┤
│  Filters: [All Projects ▾] [Owner ▾]                             │
│                                                                  │
│  ┌── Pending (5) ──────┬── In Progress (3) ──┬── Done (12) ────┐│
│  │                     │                     │                  ││
│  │  ┌───────────────┐  │  ┌───────────────┐  │  ┌────────────┐ ││
│  │  │ Phase 4:      │  │  │ Phase 2: Rust │  │  │ Phase 1:   │ ││
│  │  │ Session       │  │  │ Backend       │  │  │ Scaffold   │ ││
│  │  │ Browser       │  │  │               │  │  │            │ ││
│  │  │               │  │  │ 🔒 Blocks: #4  │  │  │ ✓ Verified │ ││
│  │  │ ⚡ P0          │  │  │ 👤 impl-agent │  │  │ 2 days ago │ ││
│  │  └───────────────┘  │  └───────────────┘  │  └────────────┘ ││
│  │                     │                     │                  ││
│  │  ┌───────────────┐  │  ┌───────────────┐  │  ┌────────────┐ ││
│  │  │ Phase 5:      │  │  │ Phase 3A:     │  │  │ Setup      │ ││
│  │  │ Session       │  │  │ UI/UX Design  │  │  │ Complete   │ ││
│  │  │ Detail        │  │  │               │  │  │            │ ││
│  │  │               │  │  │ 👤 design-agt  │  │  │ ✓ Verified │ ││
│  │  │ 🔒 Blocked    │  │  │ 3h active     │  │  │ 3 days ago │ ││
│  │  └───────────────┘  │  └───────────────┘  │  └────────────┘ ││
│  │                     │                     │                  ││
│  │  ...                │  ...                │  ...             ││
│  └─────────────────────┴─────────────────────┴──────────────────┘│
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

**Task Card:**
```
┌───────────────────────────┐
│  Phase 4: Session Browser │  Title: text-sm, semibold
│                           │
│  Implement session list   │  Desc: text-xs, muted, 2 lines max
│  with virtual scroll...   │
│                           │
│  🔒 Blocked by: #2        │  Dependencies: text-xs, warning
│  👤 impl-agent            │  Owner: text-xs, badge
│  📅 2h ago                │  Updated: text-xs, muted
└───────────────────────────┘
```

**Kanban Specs:**
- 3 columns: Pending (amber), In Progress (cyan), Done (green)
- Column header: count badge
- Cards: draggable (svelte-dnd-action)
- Blocked cards: dimmed with lock icon
- Owner: avatar/badge

**List View Alternative:**
- Data table with columns: Status, Title, Owner, Blocked By, Updated
- Sortable columns
- Status badges (colored dots)

---

## Page 5: Plan Viewer

```
┌──────────────────────────────────────────────────────────────────┐
│  Plans                                            [Search]       │
├────────────────┬─────────────────────────────────────────────────┤
│  Plan List     │  Plan Content                                   │
│                │                                                 │
│  ┌──────────┐  │  # Claude Session Manager                      │
│  │▶ 2026-02 │  │                                                │
│  │  Session  │  │  > A local desktop app for...                  │
│  │  Manager  │  │                                                │
│  │  ●●●●○○○ │  │  ## Phases                                     │
│  │  4/10     │  │                                                │
│  │  [Active] │  │  ✓ Phase 1: Scaffolding                       │
│  └──────────┘  │  → Phase 2: Rust Backend                       │
│                │  → Phase 3: UI Design                           │
│  ┌──────────┐  │  ○ Phase 4: Session Browser                    │
│  │  2026-01  │  │  ○ Phase 5: Session Detail                    │
│  │  Auth     │  │  ○ Phase 6: Tasks & Plans                     │
│  │  Module   │  │  ○ Phase 7: Analytics                         │
│  │  ●●●●●●● │  │  ○ Phase 8: Monitor                           │
│  │  7/7     │  │  ○ Phase 9: Insights                           │
│  │  [Done]   │  │  ○ Phase 10: Polish                           │
│  └──────────┘  │                                                │
│                │  ## Architecture                                │
│  ┌──────────┐  │                                                │
│  │  2026-01  │  │  ```                                          │
│  │  API v2   │  │  Frontend → Tauri → Rust → SQLite            │
│  │  ●●○○○○○ │  │  ```                                          │
│  │  2/7     │  │                                                │
│  │  [Draft]  │  │  ## Key Decisions                              │
│  └──────────┘  │  - Tech: Tauri 2 + SvelteKit 5                │
│                │  - DB: SQLite (bundled)                         │
│                │  - Search: Tantivy                              │
│                │                                                 │
│  [Filter ▾]   │  ## Success Criteria                            │
│                │  ☑ cargo test passes                            │
│                │  ☑ npm run build succeeds                       │
│                │  ☐ cargo tauri build produces .dmg              │
│                │                                                 │
└────────────────┴─────────────────────────────────────────────────┘
```

**Plan List (Left Panel):**
- Width: 280px
- Card: title, progress bar, phase count, status badge
- Progress: filled dots (●) for completed phases
- Active plan: highlighted border

**Plan Content (Right Panel):**
- Full markdown rendering (marked + highlight.js)
- Phase indicators: ✓ (done), → (in progress), ○ (pending)
- Key decisions: highlighted box
- Success criteria: checkboxes (read-only)
- Code blocks: syntax highlighted

---

## Page 6: Analytics

```
┌──────────────────────────────────────────────────────────────────┐
│  Analytics                     [7d] [30d] [90d] [All]  [Custom] │
├──────────────────────────────────────────────────────────────────┤
│  [Usage] [Tools] [Projects] [Productivity]                       │
│                                                                  │
│  ── Usage Tab ──                                                 │
│                                                                  │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐            │
│  │ Sessions │ │ Duration │ │ Messages │ │ Avg/Day  │            │
│  │ 234      │ │ 312h     │ │ 18,450   │ │ 3.2      │            │
│  │ +12 ↑7%  │ │ +15h ↑5% │ │ +892 ↑5% │ │ -0.1 ↓3% │            │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘            │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  Daily Session Duration (Last 30 days)                       ││
│  │                                                              ││
│  │  3h ┤                                              ╱╲        ││
│  │     │                                    ╱╲      ╱  ╲       ││
│  │  2h ┤           ╱╲         ╱╲╱╲       ╱  ╲   ╱    ╲      ││
│  │     │    ╱╲   ╱  ╲       ╱    ╲     ╱    ╲╱      ╲    ││
│  │  1h ┤  ╱  ╲ ╱    ╲     ╱      ╲  ╱                ╲   ││
│  │     │╱    ╲╱      ╲  ╱        ╲╱                    ╲ ││
│  │  0  ┤──────────────────╲╱────────────────────────────── ││
│  │     Jan 8    Jan 15    Jan 22    Jan 29    Feb 5         ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
│  ┌────────────────────────────┬─────────────────────────────────┐│
│  │ Peak Hours (24h)           │ Session Duration Distribution   ││
│  │                            │                                 ││
│  │     ░░░░░░▓▓▓▓░░          │  < 15m  ████████████ 45         ││
│  │   ░░      ░░  ░░▓▓        │  15-30m ██████████   38         ││
│  │  ░          ░░    ▓▓      │  30-60m ████████     32         ││
│  │ ░  12  3  6  9  12 ░      │  1-2h   ██████       24         ││
│  │  ░  am      pm      ░     │  2-4h   ████         18         ││
│  │   ░░░░░░░░░░░░░░░░░░     │  > 4h   ██           8          ││
│  └────────────────────────────┴─────────────────────────────────┘│
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

**Tab Navigation:**
- Usage | Tools | Projects | Productivity
- Underline active tab (cyan)

**Date Range Selector:**
- Preset buttons: 7d, 30d, 90d, All
- Custom: Date range picker modal

**Charts (LayerChart):**
- Area chart: Gradient fill, smooth curves
- Bar chart: Horizontal, sorted by count
- Heatmap: 24-hour clock for peak hours
- Histogram: Session duration buckets

**KPI Cards:** Same component as Dashboard

---

## Page 7: Monitor

```
┌──────────────────────────────────────────────────────────────────┐
│  Live Monitor                                   [⏸ Pause] [🔄]   │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Active Sessions                                                 │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  ● claude-session-manage    🟢 Active                        ││
│  │    main branch | 142 messages | 2h 15m | Last: Edit tool     ││
│  │    ████████████████████████████████░░░░░░░░  75% context     ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
│  Live Feed                                                       │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  14:32:15  [User]      "Add the export button to..."        ││
│  │  14:32:18  [Assistant] "I'll add the export functionality"  ││
│  │  14:32:20  [Read]      src/lib/components/ExportBtn.svelte  ││
│  │  14:32:22  [Edit]      src/lib/components/ExportBtn.svelte  ││
│  │  14:32:25  [Assistant] "Done. The export button now..."     ││
│  │  14:32:30  [User]      "Also add CSV format support"        ││
│  │  14:32:32  [Assistant] "Adding CSV export format..."        ││
│  │  14:32:33  [Read]      src/lib/utils/export.ts              ││
│  │  ▌ (auto-scroll)                                             ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
│  System Health                                                   │
│  ┌─────────────┬─────────────┬──────────────┬──────────────────┐│
│  │ Claude Ver. │ Disk Usage  │ Index Status │ Watched Dirs     ││
│  │ 2.1.32      │ 2.4 GB      │ ✓ Fresh      │ 12 projects      ││
│  │ (latest ✓)  │ ~/.claude/  │ 30s ago      │ watching...      ││
│  └─────────────┴─────────────┴──────────────┴──────────────────┘│
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

**Active Session Card:**
- Green dot: writing in last 30s
- Yellow dot: idle 30s-5min
- Gray dot: no activity > 5min
- Context bar: progress bar showing estimated context usage
- Last tool: real-time update

**Live Feed:**
- Auto-scroll (toggle with pause button)
- Message types: color-coded (User=cyan, Assistant=white, Tool=muted)
- Timestamp: monospace, text-xs
- Max 200 entries (ring buffer), virtual scroll

**System Health:**
- 4-column status cards
- Green check = healthy
- Yellow warning = attention needed
- Red error = action required

---

## Page 8: Insights

```
┌──────────────────────────────────────────────────────────────────┐
│  Insights & Habits                                               │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌─────────────────────────────┬────────────────────────────────┐│
│  │  Working Hours              │  Weekly Activity               ││
│  │                             │                                ││
│  │        12                   │  Mon ████████████████ 4.2h     ││
│  │      ░░░░░░                 │  Tue ██████████████   3.8h     ││
│  │    ░░      ▓▓               │  Wed ████████████████ 4.5h     ││
│  │   ░  9   3  ▓              │  Thu ██████████████   3.5h     ││
│  │    ░░      ▓▓               │  Fri ████████████     3.0h     ││
│  │      ░░░░▓▓                 │  Sat ██████           1.5h     ││
│  │        6                    │  Sun ████             1.0h     ││
│  │                             │                                ││
│  │  Peak: 2-5 PM              │  Avg: 3.1h/day                 ││
│  └─────────────────────────────┴────────────────────────────────┘│
│                                                                  │
│  ┌─────────────────────────────┬────────────────────────────────┐│
│  │  Tool Preferences           │  Project Focus                 ││
│  │                             │                                ││
│  │  Most Used:                 │  claude-session  ████████ 28%  ││
│  │  1. Read       (35%)       │  housesigma-ios  ██████   22%  ││
│  │  2. Edit       (22%)       │  dev-flow-mcp    █████    18%  ││
│  │  3. Bash       (18%)       │  claude-plugins  ████     14%  ││
│  │  4. Write      (12%)       │  housesigma-and  ███      10%  ││
│  │  5. Grep       ( 8%)       │  other (7)       ██        8%  ││
│  │                             │                                ││
│  │  Read/Write Ratio: 2.9:1   │  Avg Focus: 1h 45m/session    ││
│  └─────────────────────────────┴────────────────────────────────┘│
│                                                                  │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  💡 Insights                                                  ││
│  │                                                              ││
│  │  ┌────────────────────────────────────────────────────────┐  ││
│  │  │ 📊 Your sessions avg 1h 45m - consider splitting into │  ││
│  │  │    focused 30-45min sessions for better efficiency     │  ││
│  │  └────────────────────────────────────────────────────────┘  ││
│  │                                                              ││
│  │  ┌────────────────────────────────────────────────────────┐  ││
│  │  │ ⚡ Peak productivity: Tue-Wed 2-5 PM. Schedule         │  ││
│  │  │    complex tasks during this window                     │  ││
│  │  └────────────────────────────────────────────────────────┘  ││
│  │                                                              ││
│  │  ┌────────────────────────────────────────────────────────┐  ││
│  │  │ 🔧 You use Bash for 18% of operations - some may be   │  ││
│  │  │    replaceable with Read/Grep tools for efficiency     │  ││
│  │  └────────────────────────────────────────────────────────┘  ││
│  │                                                              ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

**Working Hours Clock:**
- SVG circular chart (24h)
- Radial segments, intensity by hours worked
- Center: peak time text

**Weekly Activity:**
- Horizontal bar chart by day
- Avg line across bars

**Insights Cards:**
- Icon + text, bg-elevated
- Actionable suggestions
- Generated from data analysis

---

## Page 9: Settings

```
┌──────────────────────────────────────────────────────────────────┐
│  Settings                                                        │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  General                                                         │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  Claude Data Directory                                       ││
│  │  [~/.claude/                                     ] [Browse]  ││
│  │                                                              ││
│  │  Theme              [Dark ▾]                                 ││
│  │  Language            [System ▾]                               ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
│  Indexing                                                        │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  Auto-index on launch        [Toggle: ON]                    ││
│  │  Index interval              [5 min ▾]                       ││
│  │  Last indexed                2 min ago (234 sessions)        ││
│  │                                                              ││
│  │  [Re-index All]  [Clear Index]                               ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
│  Data                                                            │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  Index size          45.2 MB                                 ││
│  │  Claude data size    2.4 GB                                  ││
│  │  Sessions indexed    234 / 234                               ││
│  │                                                              ││
│  │  [Export All Data]  [About...]                                ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
│  About                                                           │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  Claude Session Manager v0.1.0                               ││
│  │  Built with Tauri 2 + SvelteKit 5                            ││
│  │  © 2026                                                      ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

**Settings Layout:**
- Section cards with labels
- Input fields: consistent 32px height
- Toggles: shadcn Switch component
- Buttons: Secondary variant for actions, Destructive for "Clear"
- Spacing: 24px between sections

---

## Empty States

### No Sessions
```
┌──────────────────────────────────────────────────────────────────┐
│                                                                  │
│                          💬                                      │
│                                                                  │
│              No sessions found                                   │
│                                                                  │
│     Start using Claude Code and sessions                         │
│     will appear here automatically.                              │
│                                                                  │
│              [Open Claude Code]                                   │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

### No Search Results
```
┌──────────────────────────────────────────────────────────────────┐
│                                                                  │
│                          🔍                                      │
│                                                                  │
│        No results for "authentication flow"                      │
│                                                                  │
│     Try different keywords or adjust filters.                    │
│                                                                  │
│     [Clear Search]  [Reset Filters]                              │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

### First Launch
```
┌──────────────────────────────────────────────────────────────────┐
│                                                                  │
│                     Claude Session Manager                       │
│                                                                  │
│              Building index for the first time...                │
│                                                                  │
│     ████████████████████████░░░░░░░░░░  67%                     │
│     156 / 234 sessions indexed                                   │
│                                                                  │
│     This only happens once and takes a few seconds.              │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```
