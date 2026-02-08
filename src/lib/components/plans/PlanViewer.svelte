<script lang="ts">
	import type { Plan } from '$lib/types/api';
	import Dialog from '$lib/components/ui/dialog/dialog.svelte';
	import DialogContent from '$lib/components/ui/dialog/dialog-content.svelte';
	import DialogHeader from '$lib/components/ui/dialog/dialog-header.svelte';
	import DialogTitle from '$lib/components/ui/dialog/dialog-title.svelte';
	import DialogDescription from '$lib/components/ui/dialog/dialog-description.svelte';
	import Badge from '$lib/components/ui/badge/badge.svelte';
	import { Icon } from '$lib/components/icons';

	let {
		plan = $bindable(null),
		open = $bindable(false)
	}: {
		plan?: Plan | null;
		open?: boolean;
	} = $props();

	// Format timestamp
	function formatFullDate(timestamp: number): string {
		return new Date(timestamp).toLocaleString();
	}

	// Validate URL safety (prevent XSS)
	function isSafeUrl(url: string): boolean {
		return !url.match(/^(javascript|data|vbscript):/i);
	}

	// Escape HTML entities (SSR-safe)
	function escapeHTML(text: string): string {
		return text
			.replace(/&/g, '&amp;')
			.replace(/</g, '&lt;')
			.replace(/>/g, '&gt;')
			.replace(/"/g, '&quot;')
			.replace(/'/g, '&#039;');
	}

	// Simple markdown to HTML converter (basic support)
	function markdownToHTML(markdown: string): string {
		let html = markdown;

		// Code blocks
		html = html.replace(/```(\w+)?\n([\s\S]*?)```/g, (_, lang, code) => {
			return `<pre class="bg-muted rounded-md p-4 overflow-x-auto mb-4"><code class="text-sm">${escapeHTML(code.trim())}</code></pre>`;
		});

		// Inline code
		html = html.replace(/`([^`]+)`/g, (_, code) => {
			return `<code class="bg-muted px-1.5 py-0.5 rounded text-sm">${escapeHTML(code)}</code>`;
		});

		// Headers
		html = html.replace(/^### (.*$)/gim, (_, text) => `<h3 class="text-lg font-semibold mt-6 mb-3">${escapeHTML(text)}</h3>`);
		html = html.replace(/^## (.*$)/gim, (_, text) => `<h2 class="text-xl font-bold mt-8 mb-4">${escapeHTML(text)}</h2>`);
		html = html.replace(/^# (.*$)/gim, (_, text) => `<h1 class="text-2xl font-bold mt-10 mb-5">${escapeHTML(text)}</h1>`);

		// Bold and italic
		html = html.replace(/\*\*\*([^\*]+)\*\*\*/g, (_, text) => `<strong><em>${escapeHTML(text)}</em></strong>`);
		html = html.replace(/\*\*([^\*]+)\*\*/g, (_, text) => `<strong>${escapeHTML(text)}</strong>`);
		html = html.replace(/\*([^\*]+)\*/g, (_, text) => `<em>${escapeHTML(text)}</em>`);

		// Lists
		html = html.replace(/^- \[x\] (.*)$/gim, (_, text) => {
			return `<li class="flex items-center gap-2"><input type="checkbox" checked disabled class="w-4 h-4" /><span class="line-through text-muted-foreground">${escapeHTML(text)}</span></li>`;
		});
		html = html.replace(/^- \[ \] (.*)$/gim, (_, text) => {
			return `<li class="flex items-center gap-2"><input type="checkbox" disabled class="w-4 h-4" /><span>${escapeHTML(text)}</span></li>`;
		});
		html = html.replace(/^- (.*)$/gim, (_, text) => `<li class="ml-4">• ${escapeHTML(text)}</li>`);
		html = html.replace(/^(\d+)\. (.*)$/gim, (_, num, text) => `<li class="ml-4">${num}. ${escapeHTML(text)}</li>`);

		// Links (with XSS protection)
		html = html.replace(/\[([^\]]+)\]\(([^\)]+)\)/g, (_, linkText, url) => {
			if (isSafeUrl(url)) {
				return `<a href="${escapeHTML(url)}" class="text-primary hover:underline">${escapeHTML(linkText)}</a>`;
			}
			return escapeHTML(linkText); // Strip unsafe links
		});

		// Horizontal rules
		html = html.replace(/^---$/gim, '<hr class="my-6 border-border" />');

		// Paragraphs
		html = html.replace(/\n\n/g, '</p><p class="mb-4">');
		html = '<p class="mb-4">' + html + '</p>';

		// Wrap lists
		html = html.replace(/(<li.*<\/li>)/s, '<ul class="space-y-2 mb-4">$1</ul>');

		return html;
	}

	// Status color mapping
	const statusColor: Record<Plan['status'], 'default' | 'secondary' | 'outline' | 'destructive'> = {
		draft: 'outline',
		approved: 'secondary',
		in_progress: 'default',
		completed: 'default'
	};

	// Render HTML content
	let htmlContent = $derived(plan ? markdownToHTML(plan.content) : '');
</script>

<Dialog bind:open>
	<DialogContent class="max-h-[80vh] max-w-4xl overflow-y-auto">
		{#if plan}
			<DialogHeader>
				<div class="flex items-start justify-between gap-4">
					<div class="flex-1">
						<DialogTitle class="text-xl">{plan.title}</DialogTitle>
						<DialogDescription class="mt-2 font-mono text-xs">
							{plan.file_path}
						</DialogDescription>
					</div>
					<Badge variant={statusColor[plan.status]}>
						{plan.status.replace('_', ' ')}
					</Badge>
				</div>
			</DialogHeader>

			<!-- Metadata -->
			<div class="grid grid-cols-2 gap-4 rounded-lg border border-border bg-card p-4 text-sm">
				<div>
					<h4 class="mb-1 text-xs font-medium text-muted-foreground">Created</h4>
					<p>{formatFullDate(plan.created_at)}</p>
				</div>
				<div>
					<h4 class="mb-1 text-xs font-medium text-muted-foreground">Last Updated</h4>
					<p>{formatFullDate(plan.updated_at)}</p>
				</div>
			</div>

			<!-- Markdown Content -->
			<div class="prose prose-zinc dark:prose-invert max-w-none">
				{@html htmlContent}
			</div>
		{/if}
	</DialogContent>
</Dialog>

<style>
	/* Override some default prose styles for better dark mode support */
	:global(.prose) {
		color: hsl(var(--foreground));
	}

	:global(.prose h1),
	:global(.prose h2),
	:global(.prose h3) {
		color: hsl(var(--foreground));
	}

	:global(.prose code) {
		background-color: hsl(var(--muted));
		color: hsl(var(--foreground));
	}

	:global(.prose pre) {
		background-color: hsl(var(--muted));
		color: hsl(var(--foreground));
	}

	:global(.prose a) {
		color: hsl(var(--primary));
	}

	:global(.prose strong) {
		color: hsl(var(--foreground));
	}
</style>
