# Design System

> AI Dev Studio - Zinc Dark Theme

---

## Color Palette

### Background Levels

| Token | Role | Hex | HSL | Usage |
|-------|------|-----|-----|-------|
| `--bg-base` | App background | `#09090B` | 240 10% 3.9% | Main background |
| `--bg-surface` | Cards, panels | `#18181B` | 240 5.9% 10% | Card bg, sidebar bg |
| `--bg-elevated` | Popovers, dropdowns | `#27272A` | 240 3.7% 15.9% | Hover states, elevated |
| `--bg-hover` | Interactive hover | `#3F3F46` | 240 3.7% 15.9% | Button hover, row hover |

### Text Colors

| Token | Role | Hex | Usage |
|-------|------|-----|-------|
| `--text-primary` | Primary text | `#FAFAFA` | Headings, labels |
| `--text-secondary` | Body text | `#D4D4D8` | Descriptions, values |
| `--text-muted` | Muted text | `#A1A1AA` | Timestamps, hints |
| `--text-dim` | Disabled/dimmed | `#71717A` | Placeholders, disabled |

### Accent Colors

| Token | Hex | Usage |
|-------|-----|-------|
| `--accent-primary` | `#22D3EE` (Cyan 400) | Primary actions, links, active states |
| `--accent-secondary` | `#A78BFA` (Violet 400) | Secondary indicators, tags |
| `--success` | `#4ADE80` (Green 400) | Completed, success states |
| `--warning` | `#FBBF24` (Amber 400) | In progress, warnings |
| `--error` | `#F87171` (Red 400) | Errors, destructive |
| `--info` | `#60A5FA` (Blue 400) | Info badges, links |

### Chart Colors (8-color palette for data viz)

| # | Name | Hex | Usage |
|---|------|-----|-------|
| 1 | Cyan | `#22D3EE` | Primary metric |
| 2 | Violet | `#A78BFA` | Secondary metric |
| 3 | Green | `#4ADE80` | Positive/success |
| 4 | Amber | `#FBBF24` | Warnings/in-progress |
| 5 | Rose | `#FB7185` | Attention/errors |
| 6 | Blue | `#60A5FA` | Informational |
| 7 | Emerald | `#34D399` | Growth/positive |
| 8 | Orange | `#FB923C` | Supplementary |

### Heatmap Intensity Scale

| Level | Hex | Opacity | Usage |
|-------|-----|---------|-------|
| 0 (None) | `#27272A` | 100% | No activity |
| 1 (Low) | `#22D3EE` | 20% | 1-2 sessions |
| 2 (Med) | `#22D3EE` | 40% | 3-5 sessions |
| 3 (High) | `#22D3EE` | 70% | 6-10 sessions |
| 4 (Max) | `#22D3EE` | 100% | 10+ sessions |

### Border & Dividers

| Token | Hex | Usage |
|-------|-----|-------|
| `--border-default` | `#27272A` | Card borders, dividers |
| `--border-subtle` | `#3F3F46` | Input borders |
| `--border-focus` | `#22D3EE` | Focus rings |

---

## Typography

### Font Stack

```css
--font-sans: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
--font-mono: 'JetBrains Mono', 'Fira Code', 'SF Mono', Menlo, monospace;
```

### Type Scale

| Name | Size | Line Height | Weight | Usage |
|------|------|-------------|--------|-------|
| `text-2xl` | 24px | 32px | 600 | Page titles |
| `text-kpi` | 28px | 32px | 600 | KPI card values (use `tabular-nums`) |
| `text-xl` | 20px | 28px | 600 | Section headers |
| `text-lg` | 18px | 28px | 500 | Card titles |
| `text-base` | 14px | 20px | 400 | Body text, values |
| `text-sm` | 13px | 18px | 400 | Labels, metadata |
| `text-xs` | 12px | 16px | 400 | Timestamps, badges |

### Font Weights

| Weight | Value | Usage |
|--------|-------|-------|
| Regular | 400 | Body text, descriptions |
| Medium | 500 | Labels, nav items |
| Semibold | 600 | Headings, KPI values |
| Bold | 700 | Large KPI numbers |

---

## Spacing & Layout

### Grid System

- **Base unit**: 4px
- **Common spacings**: 4, 8, 12, 16, 20, 24, 32, 40, 48

### Page Layout

| Element | Value |
|---------|-------|
| Page padding | 24px |
| Section gap | 24px |
| Card padding | 16px |
| Card border-radius | 8px (0.5rem) |
| Component gap | 12px |

### Sidebar

| State | Width |
|-------|-------|
| Expanded | 240px |
| Collapsed | 64px |
| Transition | 300ms ease |

### Titlebar

| Property | Value |
|----------|-------|
| Height | 48px |
| Drag region | Full width (except buttons) |
| Background | `--bg-surface` |

### Content Area

| Property | Value |
|----------|-------|
| Max width | None (fluid) |
| Padding | 24px |
| Scroll | overflow-y-auto |

---

## Component Specs

### KPI Card

```
┌───────────────────────────┐
│  Label (text-sm, muted)   │ 16px padding
│  Value (text-2xl, bold)   │
│  Trend (text-xs + icon)   │
│  ▁▂▃▅▆▇ Sparkline         │
└───────────────────────────┘
```

| Property | Value |
|----------|-------|
| Background | `--bg-surface` |
| Border | 1px `--border-default` |
| Padding | 16px |
| Border radius | 8px |
| Min width | 180px |
| Trend up | `--success` + ArrowUp icon |
| Trend down | `--error` + ArrowDown icon |
| Sparkline height | 32px |

### Card (Generic)

| Property | Value |
|----------|-------|
| Background | `--bg-surface` |
| Border | 1px `--border-default` |
| Padding | 16px |
| Border radius | 8px |
| Hover | `--bg-elevated` (if interactive) |
| Shadow | None (flat, Linear-style) |

### Button

| Variant | Background | Text | Border |
|---------|-----------|------|--------|
| Primary | `--accent-primary` | `#09090B` | None |
| Secondary | `--bg-elevated` | `--text-primary` | 1px `--border-subtle` |
| Ghost | Transparent | `--text-muted` | None |
| Destructive | `--error` | White | None |
| Outline | Transparent | `--text-secondary` | 1px `--border-subtle` |

| Size | Height | Padding | Font |
|------|--------|---------|------|
| sm | 28px | 8px 12px | text-xs |
| default | 32px | 8px 16px | text-sm |
| lg | 36px | 8px 20px | text-base |
| icon | 32x32 | 8px | - |

### Input / Search

| Property | Value |
|----------|-------|
| Background | `--bg-base` |
| Border | 1px `--border-subtle` |
| Text | `--text-primary` |
| Placeholder | `--text-dim` |
| Height | 32px |
| Padding | 8px 12px |
| Focus ring | 2px `--border-focus` |

### Badge / Status

| Status | Background | Text |
|--------|-----------|------|
| Pending | `rgba(251,191,36,0.15)` | `--warning` |
| In Progress | `rgba(34,211,238,0.15)` | `--accent-primary` |
| Completed | `rgba(74,222,128,0.15)` | `--success` |
| Error | `rgba(248,113,113,0.15)` | `--error` |
| Draft | `rgba(161,161,170,0.15)` | `--text-muted` |

| Property | Value |
|----------|-------|
| Height | 20px |
| Padding | 2px 8px |
| Font | text-xs, medium |
| Border radius | 4px |

### Navigation Item

| State | Background | Text | Left Border |
|-------|-----------|------|-------------|
| Default | Transparent | `--text-muted` | None |
| Hover | `--bg-elevated` | `--text-primary` | None |
| Active | `--bg-elevated` | `--accent-primary` | 2px `--accent-primary` |

### Data Table Row

| State | Background |
|-------|-----------|
| Default | Transparent |
| Hover | `--bg-elevated` |
| Selected | `rgba(34,211,238,0.08)` |
| Stripe (odd) | `rgba(255,255,255,0.02)` |

### Toast / Notification

| Type | Left Border | Icon Color |
|------|------------|------------|
| Success | `--success` | `--success` |
| Error | `--error` | `--error` |
| Warning | `--warning` | `--warning` |
| Info | `--info` | `--info` |

---

## Iconography

### Library

[Lucide Icons](https://lucide.dev/) - Consistent, 24px grid, 2px stroke.

### Navigation Icons

| Page | Icon | Lucide Name |
|------|------|-------------|
| Dashboard | Home grid | `LayoutDashboard` |
| Sessions | Message bubbles | `MessageSquare` |
| Tasks | Checkbox list | `CheckSquare` |
| Plans | Document | `FileText` |
| Analytics | Bar chart | `BarChart3` |
| Monitor | Activity pulse | `Activity` |
| Insights | Lightbulb | `Lightbulb` |
| Settings | Gear | `Settings` |

### Common Action Icons

| Action | Icon |
|--------|------|
| Search | `Search` |
| Filter | `Filter` |
| Sort | `ArrowUpDown` |
| Export | `Download` |
| Expand | `ChevronDown` |
| Collapse | `ChevronRight` |
| External link | `ExternalLink` |
| Copy | `Copy` |
| Refresh | `RefreshCw` |
| Close | `X` |

---

## Shadows & Elevation

| Level | Shadow | Usage |
|-------|--------|-------|
| 0 | None | Cards (flat design) |
| 1 | `0 1px 2px rgba(0,0,0,0.3)` | Dropdowns |
| 2 | `0 4px 12px rgba(0,0,0,0.4)` | Modals, popovers |
| 3 | `0 8px 24px rgba(0,0,0,0.5)` | Command palette |

---

## Responsive Breakpoints

| Name | Width | Layout |
|------|-------|--------|
| Desktop | >= 1200px | Full layout, sidebar expanded |
| Laptop | 1024-1199px | Sidebar auto-collapsed |
| Tablet | 768-1023px | Sidebar collapsed, simplified |
| Mobile | < 768px | Not supported (desktop app) |

---

## CSS Custom Properties (Implementation)

> **Note**: Latest shadcn-svelte (2025+) uses OKLCH for perceptually uniform colors.
> OKLCH provides better gradient transitions and is recommended for data viz.
> The hex values in tables above remain the reference; OKLCH is the implementation format.

```css
.dark {
  /* Surfaces */
  --background: oklch(0.145 0 0);         /* #09090B zinc-950 */
  --foreground: oklch(0.985 0 0);         /* #FAFAFA  zinc-50  */
  --card: oklch(0.205 0 0);              /* #18181B zinc-900 */
  --card-foreground: oklch(0.985 0 0);
  --popover: oklch(0.269 0 0);           /* #27272A zinc-800 */
  --popover-foreground: oklch(0.985 0 0);

  /* Interactive */
  --primary: oklch(0.922 0 0);            /* #E4E4E7 zinc-200 */
  --primary-foreground: oklch(0.205 0 0);
  --secondary: oklch(0.269 0 0);          /* #27272A zinc-800 */
  --secondary-foreground: oklch(0.985 0 0);

  /* Muted / Accent */
  --muted: oklch(0.269 0 0);
  --muted-foreground: oklch(0.708 0 0);   /* #A1A1AA zinc-400 */
  --accent: oklch(0.371 0 0);            /* #3F3F46 zinc-700 */
  --accent-foreground: oklch(0.985 0 0);

  /* Semantic */
  --destructive: oklch(0.704 0.191 22.216); /* Red 400 */

  /* Borders (alpha-based: adapts to any surface) */
  --border: oklch(1 0 0 / 10%);           /* white at 10% */
  --input: oklch(1 0 0 / 15%);            /* white at 15% */
  --ring: oklch(0.556 0 0);               /* zinc-500 focus ring */

  /* Chart palette (8 colors for data viz) */
  --chart-1: oklch(0.75 0.15 195);        /* Cyan */
  --chart-2: oklch(0.65 0.20 290);        /* Violet */
  --chart-3: oklch(0.75 0.18 155);        /* Green */
  --chart-4: oklch(0.80 0.16 85);         /* Amber */
  --chart-5: oklch(0.65 0.20 10);         /* Rose */
  --chart-6: oklch(0.65 0.18 255);        /* Blue */
  --chart-7: oklch(0.70 0.15 165);        /* Emerald */
  --chart-8: oklch(0.70 0.18 50);         /* Orange */
}
```

---

## Implementation Notes for Frontend Dev

### Density Toggle (Optional Enhancement)

Offer compact vs comfortable density (Linear-style):

| Mode | Row Height | Card Padding | Font |
|------|-----------|-------------|------|
| Compact | 32px | 12px | 13px |
| Comfortable | 44px | 16px | 14px |

### Dark Mode Readability Rules

- Never use pure white `#fff` for body text — use zinc-50 `#fafafa`
- Reduce font weight by one step vs light mode (bold → semibold)
- Increase line-height by ~2px for body text (halation compensation)
- Use `-webkit-font-smoothing: antialiased`
- KPI values: use `font-variant-numeric: tabular-nums` for aligned digits

### Reduced Motion Support

```css
@media (prefers-reduced-motion: reduce) {
  * {
    animation-duration: 0.01ms !important;
    transition-duration: 0.01ms !important;
  }
}
```
```
