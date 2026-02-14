<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import { invoke } from '@tauri-apps/api/core';
	import type { Session, TokenUsage } from '$lib/types/backend';
	import MessageTimeline from '$lib/components/sessions/MessageTimeline.svelte';
	import SessionMetadata from '$lib/components/sessions/SessionMetadata.svelte';
	import SessionTimeline from '$lib/components/sessions/SessionTimeline.svelte';
	import CostTimeline from '$lib/components/sessions/CostTimeline.svelte';
	import { getSessionCost } from '$lib/api/cost';
	import { Icon } from '$lib/components/icons';
	import { getUserFriendlyError } from '$lib/utils/errors';
	import { isTauri } from '$lib/utils/tauri';

	const sessionId = $derived($page.params.id);
	const isInTauri = isTauri();

	let session = $state<Session | null>(null);
	let tokenUsages = $state<TokenUsage[]>([]);
	let loading = $state(true);
	let error = $state<string | null>(null);
	let exporting = $state(false);

	onMount(() => {
		loadSession();
	});

	async function loadSession() {
		loading = true;
		error = null;

		if (!isInTauri) {
			error = 'Session details are only available in Tauri mode. Run: cargo tauri dev';
			loading = false;
			return;
		}

		try {
			const id = sessionId ?? '';
			const [sessionResult, costResult] = await Promise.all([
				invoke<Session>('get_session', { id }),
				getSessionCost(id)
			]);
			session = sessionResult;
			tokenUsages = costResult;
		} catch (err) {
			error = getUserFriendlyError(err);
			console.error('Failed to load session:', err);
		} finally {
			loading = false;
		}
	}

	async function exportSession() {
		if (!session) return;

		exporting = true;
		try {
			let markdown: string;

			if (isInTauri) {
				markdown = await invoke<string>('export_session', {
					sessionId: session.id,
					format: 'markdown'
				});
			} else {
				markdown = `# Session: ${session.project_name}\n\n${session.messages.map(m => `## ${m.type}\n${m.content || m.tool_name || ''}`).join('\n\n')}`;
			}

			const blob = new Blob([markdown], { type: 'text/markdown' });
			const url = URL.createObjectURL(blob);
			const a = document.createElement('a');
			a.href = url;
			a.download = `session-${session.project_name}-${new Date(session.started_at).toISOString().split('T')[0]}.md`;
			document.body.appendChild(a);
			a.click();
			document.body.removeChild(a);
			URL.revokeObjectURL(url);
		} catch (err) {
			console.error('Failed to export session:', err);
			alert('Failed to export session: ' + getUserFriendlyError(err));
		} finally {
			exporting = false;
		}
	}

	function goBack() {
		window.history.back();
	}
</script>

<svelte:head>
	<title>
		{session ? `${session.project_name} - Session` : 'Loading...'} - Prism
	</title>
</svelte:head>

<div class="space-y-6">
	{#if loading}
		<div class="flex h-64 items-center justify-center">
			<div class="text-center">
				<div
					class="inline-block h-8 w-8 animate-spin rounded-full border-4 border-solid border-primary border-r-transparent"
				></div>
				<p class="mt-4 text-sm text-muted-foreground">Loading session...</p>
			</div>
		</div>
	{:else if error}
		<div class="flex h-64 items-center justify-center">
			<div class="text-center">
				<Icon size={48}>
					{#snippet children()}
						<path
							d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-2h2v2zm0-4h-2V7h2v6z"
						/>
					{/snippet}
				</Icon>
				<h3 class="mt-4 text-lg font-medium">Failed to load session</h3>
				<p class="mt-2 text-sm text-muted-foreground">{error}</p>
				<div class="mt-4 flex justify-center gap-2">
					<button
						onclick={goBack}
						class="rounded-md border border-border px-4 py-2 text-sm font-medium hover:bg-accent"
					>
						Go Back
					</button>
					<button
						onclick={loadSession}
						class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90"
					>
						Retry
					</button>
				</div>
			</div>
		</div>
	{:else if session}
		<!-- Header -->
		<div class="flex items-center justify-between">
			<div class="flex items-center gap-3">
				<button
					onclick={goBack}
					class="flex h-9 w-9 items-center justify-center rounded-md border border-border hover:bg-accent"
					title="Go Back"
				>
					<Icon size={20}>
						{#snippet children()}
							<path d="M15 18l-6-6 6-6" />
						{/snippet}
					</Icon>
				</button>
				<div>
					<h1 class="text-2xl font-bold">{session.project_name}</h1>
					{#if session.git_branch}
						<div class="mt-1 flex items-center gap-2">
							<Icon size={14}>
								{#snippet children()}
									<path
										d="M16 8A8 8 0 1 1 0 8a8 8 0 0 1 16 0zM5.354 4.646a.5.5 0 1 0-.708.708L7.293 8l-2.647 2.646a.5.5 0 0 0 .708.708L8 8.707l2.646 2.647a.5.5 0 0 0 .708-.708L8.707 8l2.647-2.646a.5.5 0 0 0-.708-.708L8 7.293 5.354 4.646z"
									/>
								{/snippet}
							</Icon>
							<span class="text-sm text-muted-foreground">{session.git_branch}</span>
						</div>
					{/if}
				</div>
			</div>

			<button
				onclick={exportSession}
				disabled={exporting}
				class="flex h-9 items-center gap-2 rounded-md border border-border bg-background px-3 text-sm hover:bg-accent disabled:opacity-50"
				title="Export Session"
			>
				<Icon size={16}>
					{#snippet children()}
						<path d="M4 17v2a2 2 0 002 2h12a2 2 0 002-2v-2M7 11l5 5 5-5M12 4v12" />
					{/snippet}
				</Icon>
				<span>{exporting ? 'Exporting...' : 'Export'}</span>
			</button>
		</div>

		<!-- Session Rhythm Timeline -->
		<SessionTimeline {session} {tokenUsages} />

		<div class="grid gap-6 lg:grid-cols-3">
			<!-- Main Content: Message Timeline -->
			<div class="lg:col-span-2">
				<MessageTimeline {session} />
			</div>

			<!-- Sidebar: Cost Timeline + Metadata -->
			<div class="lg:col-span-1 space-y-4">
				<CostTimeline {tokenUsages} />
				<SessionMetadata {session} />
			</div>
		</div>
	{/if}
</div>
