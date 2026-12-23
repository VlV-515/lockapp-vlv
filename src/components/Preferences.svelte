<script lang="ts">
  import { Archive, Info, KeyRound, SlidersHorizontal } from '@lucide/svelte';
  import { app, t } from '../lib/app.svelte';
  import { nextTab, PANES, type Pane } from '../lib/logic';
  import type { State } from '../lib/types';
  import About from './About.svelte';
  import Backup from './Backup.svelte';
  import General from './General.svelte';
  import Security from './Security.svelte';

  const { state: current }: { state: State } = $props();
  const ICONS = { general: SlidersHorizontal, security: KeyRound, backup: Archive, about: Info };
  const VIEWS = { general: General, security: Security, backup: Backup, about: About };
  const View = $derived(VIEWS[app.pane]);
  let tabs = $state<HTMLElement>()!;

  function onkeydown(event: KeyboardEvent) {
    const next = nextTab<Pane>(PANES, app.pane, event.key);
    if (!next) return;
    event.preventDefault();
    app.pane = next;
    tabs.querySelectorAll('button')[PANES.indexOf(next)].focus();
  }
</script>

<div class="window">
  <aside data-tauri-drag-region>
    <div class="tabs" role="tablist" aria-orientation="vertical" aria-label={t('settings')} tabindex="-1" bind:this={tabs} {onkeydown}>
      {#each PANES as pane (pane)}
        {const Icon = $derived(ICONS[pane])}
        <button id="tab-{pane}" role="tab" aria-selected={app.pane === pane} aria-controls="pane" tabindex={app.pane === pane ? 0 : -1} onclick={() => (app.pane = pane)}>
          <Icon size={16} />{t(pane)}
        </button>
      {/each}
    </div>
  </aside>
  <main>
    <header data-tauri-drag-region><h1 data-tauri-drag-region>{t(app.pane)}</h1></header>
    <div id="pane" class="pane" role="tabpanel" aria-labelledby="tab-{app.pane}">
      {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
      <View state={current} />
    </div>
  </main>
</div>

<style>
  .window { display: grid; grid-template-columns: 184px minmax(0, 1fr); height: 100%; background: var(--bg); }
  /* The window buttons of macOS sit on the top of the sidebar. */
  aside { background: var(--panel); border-right: 1px solid var(--line); padding: 52px 10px 14px; }
  .tabs { display: grid; gap: 2px; }
  .tabs button { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 10px; border-radius: 8px; color: var(--muted); text-align: left; }
  .tabs button:hover { color: var(--ink); }
  .tabs [aria-selected='true'] { background: var(--raised); color: var(--ink); font-weight: 600; }
  .tabs [aria-selected='true'] :global(svg) { color: var(--accent-ink); }
  main { display: flex; flex-direction: column; min-height: 0; }
  header { padding: 20px 24px 4px; }
  h1 { font-size: 20px; font-weight: 650; letter-spacing: -0.01em; }
  .pane { flex: 1; overflow-y: auto; padding: 0 24px 24px; }
  .error { color: var(--danger); margin-top: 12px; }
</style>
