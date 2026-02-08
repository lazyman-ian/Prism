# Interaction Specs

> Keyboard shortcuts, states, transitions, and micro-interactions

---

## Keyboard Shortcuts

### Global (Available everywhere)

| Shortcut | Action | Context |
|----------|--------|---------|
| `Cmd+K` | Open command palette | Global search |
| `Cmd+F` | Search within current view | Page-specific search |
| `Cmd+,` | Open Settings | Navigate to settings |
| `Cmd+1` - `Cmd+8` | Switch pages | Dashboard=1, Sessions=2, etc. |
| `Cmd+[` | Navigate back | Browser-style |
| `Cmd+]` | Navigate forward | Browser-style |
| `Cmd+\` | Toggle sidebar | Expand/collapse |

### Session Browser

| Shortcut | Action |
|----------|--------|
| `↑` / `↓` | Move selection in session list |
| `Enter` | Open selected session |
| `Cmd+Shift+F` | Focus filter bar |
| `Escape` | Clear search / close filters |

### Session Detail

| Shortcut | Action |
|----------|--------|
| `Cmd+↑` | Jump to previous user message |
| `Cmd+↓` | Jump to next user message |
| `J` / `K` | Scroll down/up (vim-style) |
| `Cmd+C` | Copy selected message |
| `T` | Toggle tool call expansion |
| `Cmd+E` | Export session |
| `Escape` | Back to session list |

### Task Board

| Shortcut | Action |
|----------|--------|
| `Tab` | Move focus between columns |
| `↑` / `↓` | Move between cards in column |
| `Enter` | Open task detail |
| `Escape` | Close detail |

### Command Palette (Cmd+K)

| Shortcut | Action |
|----------|--------|
| `↑` / `↓` | Navigate results |
| `Enter` | Select result |
| `Escape` | Close palette |
| `Tab` | Switch result category |

---

## Hover States

### Interactive Elements

| Element | Default | Hover | Active/Pressed |
|---------|---------|-------|----------------|
| Nav item | bg-transparent | bg-elevated | bg-elevated + cyan text |
| Table row | bg-transparent | bg-elevated | bg-elevated |
| Card | bg-surface | bg-surface + border-subtle | Scale 0.99 |
| Button (primary) | bg-cyan-400 | bg-cyan-300 | bg-cyan-500 |
| Button (ghost) | bg-transparent | bg-elevated | bg-hover |
| Link | text-cyan-400 | underline | text-cyan-300 |
| Icon button | text-muted | text-primary | text-primary |

### Transition Duration

| Type | Duration | Easing |
|------|----------|--------|
| Background color | 150ms | ease |
| Text color | 150ms | ease |
| Border | 150ms | ease |
| Transform | 200ms | ease-out |
| Sidebar width | 300ms | ease |
| Page transition | 200ms | ease-out |

---

## Loading States

### Levels (based on Business Logic BR-004)

| Duration | Indicator | Component |
|----------|-----------|-----------|
| < 100ms | None | - |
| 100ms - 500ms | Spinner | `Loader2` icon (animated) |
| 500ms - 2s | Skeleton | Placeholder content |
| 2s - 10s | Progress bar | Determinate bar |
| > 10s | Progress + cancel | Bar + cancel button |

### Skeleton Patterns

**KPI Card Skeleton:**
```
┌───────────────────────────┐
│  ▓▓▓▓▓▓▓ (label)         │
│  ▓▓▓▓▓▓▓▓▓▓▓ (value)     │
│  ▓▓▓▓ (trend)            │
│  ▓▓▓▓▓▓▓▓▓▓▓▓ (sparkline)│
└───────────────────────────┘
```

**Table Row Skeleton:**
```
│  ▓▓  ▓▓▓▓▓▓▓▓▓▓  ▓▓▓▓  ▓▓▓  ▓▓▓▓▓  ▓▓▓▓▓▓ │
│  ▓▓  ▓▓▓▓▓▓▓▓    ▓▓▓   ▓▓   ▓▓▓▓   ▓▓▓▓▓  │
│  ▓▓  ▓▓▓▓▓▓▓▓▓   ▓▓▓▓  ▓▓▓  ▓▓▓▓▓  ▓▓▓▓   │
```

**Skeleton Animation:**
- Pulse animation: opacity 0.4 → 1.0 → 0.4
- Duration: 1.5s
- Tailwind: `animate-pulse`

### Indexing Progress

```
Building index...

████████████████████░░░░░░░░░░  67%
156 / 234 sessions indexed

[Cancel]
```

- Determinate progress bar
- Show count: X / total
- Cancel button for long operations

---

## Error States

### Error Levels

| Level | Display | Duration | User Action |
|-------|---------|----------|-------------|
| Info | Toast (bottom-right) | 5s auto-dismiss | None |
| Warning | Toast (persistent) | Until dismissed | Acknowledge |
| Error | Inline + toast | Persistent | Retry/Fix |
| Fatal | Full-page | Persistent | Restart/Reset |

### Error Patterns

**Toast Notification:**
```
┌─────────────────────────────────────┐
│ ⚠ Index Warning                  × │
│                                     │
│ 3 sessions could not be parsed.     │
│ Corrupted JSONL data detected.      │
│                                     │
│ [View Details]  [Dismiss]           │
└─────────────────────────────────────┘
```
- Position: bottom-right
- Width: 360px
- Slide-in from right, 300ms
- Stack: max 3 visible

**Inline Error (within component):**
```
┌──────────────────────────────────────┐
│ ⚠ Failed to load session            │
│                                      │
│ The JSONL file may be corrupted.     │
│                                      │
│ [Retry]  [View Raw File]             │
└──────────────────────────────────────┘
```
- Red-tinted background: `rgba(248,113,113,0.08)`
- Red left border: 2px
- Inside the component where error occurred

**Permission Error:**
```
┌──────────────────────────────────────┐
│ 🔒 Permission Required               │
│                                      │
│ Cannot access ~/.claude/ directory.  │
│                                      │
│ Grant file access in:                │
│ System Settings → Privacy → Files    │
│                                      │
│ [Open Settings]  [Retry]             │
└──────────────────────────────────────┘
```

**Empty State with Action:**
```
┌──────────────────────────────────────┐
│                                      │
│           No data available          │
│                                      │
│  Claude Code data not detected.      │
│  Make sure Claude Code is installed. │
│                                      │
│  [Configure Path]                    │
│                                      │
└──────────────────────────────────────┘
```

---

## Transitions

### Page Navigation

| Property | Value |
|----------|-------|
| Type | Fade + slide |
| Duration | 200ms |
| Easing | ease-out |
| Direction | Slide-right for forward, slide-left for back |

### Sidebar

| Property | Value |
|----------|-------|
| Expand/collapse | 300ms ease |
| Content fade | 150ms (text appears/disappears) |
| Icon rotate | 300ms (chevron rotation) |

### Modal / Dialog

| Property | Value |
|----------|-------|
| Backdrop | Fade in 200ms, bg-black/50 |
| Content | Scale from 0.95 → 1.0, 200ms |
| Close | Reverse, 150ms |

### Command Palette

| Property | Value |
|----------|-------|
| Open | Backdrop fade 150ms + content scale 200ms |
| Results | Stagger: each item 30ms delay |
| Close | Fade out 100ms |

### Tool Call Expand/Collapse

| Property | Value |
|----------|-------|
| Height | Animate from 40px → auto, 200ms |
| Chevron | Rotate 90deg, 200ms |
| Content | Fade in 150ms (after height) |

### Card Hover

| Property | Value |
|----------|-------|
| Background | 150ms ease |
| No scale transform | Keep flat, Linear-style |

### Toast

| Property | Value |
|----------|-------|
| Enter | Slide from right 300ms + fade |
| Stack | Push down existing, 200ms |
| Dismiss | Slide right + fade, 200ms |
| Auto-dismiss | 5s delay |

---

## Scroll Behavior

### Virtual Scrolling

Used in:
- Session list (1000+ items)
- Live monitor feed (200 items, ring buffer)
- Conversation view (large sessions)

**Specs:**
- Item height: fixed 40px (list view) or estimated (conversation)
- Overscan: 5 items above and below
- Scroll restoration: remember position per page

### Scroll Indicators

- **Conversation view**: Progress indicator at bottom showing "Message X of Y"
- **Session list**: Subtle shadow at top when scrolled
- **Smooth scroll**: `scroll-behavior: smooth` for programmatic scrolling

---

## Focus Management

### Focus Ring

| Property | Value |
|----------|-------|
| Style | 2px solid cyan-400 |
| Offset | 2px |
| Visible | Only on keyboard navigation (`:focus-visible`) |

### Tab Order

1. Titlebar buttons (min, max, close)
2. Sidebar navigation items
3. Main content area (page-specific)
4. Status bar

### Focus Trapping

- Command palette: Focus trapped inside when open
- Modals/dialogs: Focus trapped inside when open
- Return focus to trigger element on close

---

## Drag and Drop (Task Board)

### Visual Feedback

| State | Visual |
|-------|--------|
| Draggable | Cursor: grab |
| Dragging | Card elevated (shadow-2), opacity 0.9, cursor: grabbing |
| Drop target | Column highlight (cyan border, 2px dashed) |
| Invalid drop | Red highlight |
| Dropped | Card settles with spring animation, 300ms |

### Library

- `svelte-dnd-action` for Svelte 5 compatible DnD
- Touch support not required (desktop app)

---

## Responsive Behavior

### Sidebar Collapse

| Window Width | Sidebar |
|-------------|---------|
| >= 1200px | Expanded (240px) |
| < 1200px | Collapsed (64px) |
| User toggle | Override auto-collapse |

### Content Reflow

| Width | Layout Change |
|-------|--------------|
| >= 1200px | Full layouts as wireframed |
| 1024-1199px | Dashboard: 2 KPI per row instead of 4 |
| < 1024px | Analytics: stack charts vertically |

---

## Accessibility

### ARIA

- All interactive elements have `aria-label`
- Navigation uses `aria-current="page"`
- Expandable sections use `aria-expanded`
- Live regions for updates: `aria-live="polite"`
- Status badges use `role="status"`

### Color Contrast

- Text on dark bg: minimum 4.5:1 ratio
- Large text (24px+): minimum 3:1 ratio
- Interactive elements: visible focus indicators
- Never rely on color alone for information

### Screen Reader

- Semantic HTML: `nav`, `main`, `aside`, `header`
- Skip link: "Skip to main content" (hidden until focused)
- Announce page changes: `aria-live` region
- Table with proper `th` and `scope` attributes
