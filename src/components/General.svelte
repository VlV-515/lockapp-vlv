<script lang="ts">
  import { Calendar, FileText, Folder, LayoutGrid, Settings } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';
  import type { TextKey } from '../lib/logic';
  import type { Language, MenuBarIcon, State, Theme } from '../lib/types';
  import Mark from './Mark.svelte';
  import Segments from './Segments.svelte';
  import Switch from './Switch.svelte';

  const { state }: { state: State } = $props();
  const languages: { value: Language; text: string }[] = [
    { value: 'english', text: 'English' },
    { value: 'spanishMexico', text: 'Español' },
  ];
  const themes: { value: Theme; text: string }[] = $derived([
    { value: 'dark', text: t('themeDark') },
    { value: 'light', text: t('themeLight') },
    { value: 'system', text: t('themeSystem') },
  ]);
  const icons: { value: MenuBarIcon; text: TextKey; icon: typeof Folder | null }[] = [
    { value: 'lock', text: 'iconLock', icon: null },
    { value: 'document', text: 'iconDocument', icon: FileText },
    { value: 'folder', text: 'iconFolder', icon: Folder },
    { value: 'calendar', text: 'iconCalendar', icon: Calendar },
    { value: 'grid', text: 'iconGrid', icon: LayoutGrid },
    { value: 'gear', text: 'iconGear', icon: Settings },
  ];
</script>

<section class="group">
  <h2>{t('protection')}</h2>
  <div class="card">
    <Switch label={t('activate')} hint={t('monitorHint')} on={state.locking} onchange={actions.locking} />
    <Switch
      label={t('startAtLogin')}
      hint={state.launchAtLogin && state.loginItem === 'approval' ? t('loginApproval') : undefined}
      error={state.loginError}
      on={state.launchAtLogin}
      onchange={actions.launchAtLogin}
    />
  </div>
</section>

<section class="group">
  <h2>{t('appearance')}</h2>
  <div class="card">
    <div class="line">{t('language')}<Segments name="language" label={t('language')} value={state.language} options={languages} onselect={actions.language} /></div>
    <div class="line">{t('theme')}<Segments name="theme" label={t('theme')} value={state.theme} options={themes} onselect={actions.theme} /></div>
  </div>
</section>

<section class="group">
  <h2>{t('menuBarIcon')}</h2>
  <div class="card icons">
    <div class="choices" role="radiogroup" aria-label={t('menuBarIcon')}>
      {#each icons as { value, text, icon: Icon } (value)}
        <label>
          <input type="radio" name="icon" {value} checked={state.menuBarIcon === value} onchange={() => actions.menuBarIcon(value)} />
          <span class="tile">{#if Icon}<Icon size={20} />{:else}<Mark size={20} />{/if}</span>
          <span class="name">{t(text)}</span>
        </label>
      {/each}
    </div>
    <p class="hint">{t('menuBarIconHint')}</p>
  </div>
</section>

<style>
  .icons { padding: 14px; }
  .choices { display: grid; grid-template-columns: repeat(6, 1fr); gap: 8px; }
  label { position: relative; display: grid; justify-items: center; gap: 6px; }
  input { position: absolute; inset: 0; margin: 0; opacity: 0; }
  .tile { display: grid; place-items: center; width: 100%; height: 46px; border: 1px solid var(--line); border-radius: 10px; background: var(--bg); color: var(--muted); }
  label:hover .tile { border-color: var(--muted); }
  input:checked + .tile { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); color: var(--ink); }
  input:focus-visible + .tile { outline: 2px solid var(--accent); outline-offset: 2px; }
  .name { font-size: 12px; color: var(--muted); }
  input:checked ~ .name { color: var(--ink); font-weight: 600; }
  .icons .hint { margin-top: 12px; }
</style>
