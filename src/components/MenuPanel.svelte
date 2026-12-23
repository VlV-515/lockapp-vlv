<script lang="ts">
  import { AppWindow, Info, Plus, Power, Settings, ShieldOff, X } from '@lucide/svelte';
  import { actions, app, t } from '../lib/app.svelte';
  import type { State } from '../lib/types';
  import Mark from './Mark.svelte';
  import PasswordForm from './PasswordForm.svelte';

  const { state }: { state: State } = $props();
</script>

<svelte:window onkeydown={(event) => event.key === 'Escape' && void actions.closeMenu()} />

<main>
  {#if !state.unlocked}
    <div class="locked"><PasswordForm /></div>
  {:else}
    <header>
      <Mark size={22} />
      <h1>{t('protectedApps')}</h1>
      <button class="icon-button" aria-label={t('addApp')} title={t('addApp')} onclick={actions.add}><Plus size={17} /></button>
    </header>
    {#if !state.locking}
      <p class="off"><ShieldOff size={15} />{t('protectionOff')}</p>
    {/if}
    {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
    {#if state.applications.length}
      <ul>
        {#each state.applications as application (application.id)}
          <li>
            {#if application.icon}
              <img src="data:image/{application.icon.startsWith('PHN2') ? 'svg+xml' : 'png'};base64,{application.icon}" alt="" width="32" height="32" draggable="false" />
            {:else}
              <AppWindow size={32} strokeWidth={1.25} />
            {/if}
            <div>
              <p class="name cut">{application.name}</p>
              {#if application.bundle}<p class="bundle cut muted">{application.bundle}</p>{/if}
            </div>
            <button class="icon-button" aria-label="{t('remove')} {application.name}" title={t('remove')} onclick={() => actions.remove(application.id)}><X size={15} /></button>
          </li>
        {/each}
      </ul>
    {:else}
      <div class="center empty">
        <h2>{t('noLockedApps')}</h2>
        <p class="muted">{t('noLockedAppsHint')}</p>
        <button class="button primary" onclick={actions.add}><Plus size={15} strokeWidth={2.5} />{t('addApp')}</button>
      </div>
    {/if}
    <footer>
      <button onclick={() => actions.preferences('general')}><Settings size={14} />{t('settings')}</button>
      <button onclick={() => actions.preferences('about')}><Info size={14} />{t('about')}</button>
      <button onclick={actions.quit}><Power size={14} />{t('quit')}</button>
    </footer>
  {/if}
</main>

<style>
  main { display: flex; flex-direction: column; height: 100%; overflow: hidden; background: var(--bg); border: 1px solid var(--line); border-radius: 14px; }
  /* The window is only this tall while it is locked: `src-tauri/src/menu_panel.rs`. */
  .locked { padding: 9px; }
  .center { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; }
  header { display: flex; align-items: center; gap: 10px; padding: 13px 12px 11px 16px; border-bottom: 1px solid var(--line); }
  h1 { flex: 1; font-size: 14px; font-weight: 650; }
  .off { display: flex; align-items: center; gap: 8px; margin: 10px 12px 0; padding: 8px 10px; border-radius: 8px; background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent-ink); font-weight: 500; }
  .error { margin: 10px 16px 0; color: var(--danger); }
  ul { flex: 1; overflow-y: auto; padding: 6px; list-style: none; }
  li { display: flex; align-items: center; gap: 10px; padding: 7px 6px 7px 10px; border-radius: 9px; }
  li:hover { background: var(--panel); }
  li div { flex: 1; }
  .name { font-weight: 600; }
  .bundle { font-size: 11px; }
  .empty { padding: 0 32px; text-align: center; }
  .empty h2 { font-size: 15px; font-weight: 650; }
  .empty p { margin: 4px 0 18px; }
  footer { display: flex; gap: 4px; padding: 7px; border-top: 1px solid var(--line); background: var(--panel); }
  footer button { flex: auto; display: flex; align-items: center; justify-content: center; gap: 6px; height: 30px; padding: 0 6px; border-radius: 8px; color: var(--muted); white-space: nowrap; }
  footer button:hover { background: var(--raised); color: var(--ink); }
</style>
