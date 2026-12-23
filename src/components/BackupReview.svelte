<script lang="ts">
  import { AppWindow, CircleCheck, TriangleAlert } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';
  import type { TextKey } from '../lib/logic';
  import type { Preview, Values } from '../lib/types';

  interface Props {
    preview: Preview;
    onimported: () => void;
    oncancel: () => void;
  }
  const { preview, onimported, oncancel }: Props = $props();
  let waiting = $state(false);
  let problem = $state('');

  const capital = (name: string) => name[0].toUpperCase() + name.slice(1);
  const onOff = (on: boolean) => t(on ? 'on' : 'off');
  const rows: { label: TextKey; show: (values: Values) => string }[] = [
    { label: 'activate', show: (v) => onOff(v.locking) },
    { label: 'startAtLogin', show: (v) => onOff(v.launchAtLogin) },
    { label: 'language', show: (v) => (v.language === 'english' ? 'English' : 'Español') },
    { label: 'theme', show: (v) => t(`theme${capital(v.theme)}` as TextKey) },
    { label: 'menuBarIcon', show: (v) => t(`icon${capital(v.menuBarIcon)}` as TextKey) },
  ];

  async function accept() {
    waiting = true;
    problem = await actions.restoreBackup();
    waiting = false;
    if (!problem) onimported();
  }

  // Esc, which cannot stop an import that already started.
  function onescape(event: Event) {
    event.preventDefault();
    if (!waiting) oncancel();
  }

  const open = (dialog: HTMLDialogElement) => dialog.showModal();
</script>

<dialog aria-labelledby="review-title" aria-describedby="review-hint" oncancel={onescape} {@attach open}>
  <header>
    <h1 id="review-title">{t('reviewBackup')}</h1>
    <p id="review-hint" class="muted">{t('reviewHint')}</p>
  </header>
  <div class="content">
    <h2>{t('protectedApps')} ({preview.applications.length})</h2>
    {#if preview.applications.length}
      <ul class="card">
        {#each preview.applications as application (application.id)}
          <li class="line">
            {#if application.icon}
              <img src="data:image/{application.icon.startsWith('PHN2') ? 'svg+xml' : 'png'};base64,{application.icon}" alt="" width="28" height="28" draggable="false" />
            {:else}
              <AppWindow size={28} strokeWidth={1.25} />
            {/if}
            <div class="name">
              <p class="cut">{application.name}</p>
              {#if application.bundle}<p class="hint cut">{application.bundle}</p>{/if}
            </div>
            <span class={['status', { missing: !application.installed }]}>
              {#if application.installed}<CircleCheck size={15} />{t('installed')}{:else}<TriangleAlert size={15} />{t('notInstalled')}{/if}
            </span>
          </li>
        {/each}
      </ul>
      {#if preview.applications.some((application) => !application.installed)}
        <p class="hint">{t('notInstalledHint')}</p>
      {/if}
    {:else}
      <p class="muted">{t('noBackupApps')}</p>
    {/if}

    {#if preview.removed.length}
      <h2>{t('removedApps')} ({preview.removed.length})</h2>
      <p class="removed">{preview.removed.join(', ')}</p>
      <p class="hint">{t('removedAppsHint')}</p>
    {/if}

    <h2>{t('settings')}</h2>
    <dl class="card">
      {#each rows as { label, show } (label)}
        {const before = $derived(show(preview.before))}
        {const after = $derived(show(preview.after))}
        <div class="line">
          <dt>{t(label)}</dt>
          <dd>{#if before !== after}<span class="muted">{t('currentValue')} {before}</span>{/if}<strong class={{ changed: before !== after }}>{after}</strong></dd>
        </div>
      {/each}
      <div class="line">
        <dt>{t('masterPassword')}</dt>
        <dd><strong class={{ changed: preview.passwordChanges }}>{t(preview.passwordChanges ? 'passwordChanges' : 'passwordStays')}</strong></dd>
      </div>
    </dl>
  </div>
  <footer>
    <p class="error" role="alert">{problem}</p>
    <!-- svelte-ignore a11y_autofocus -->
    <button class="button" autofocus disabled={waiting} onclick={oncancel}>{t('cancel')}</button>
    <button class="button primary" disabled={waiting} onclick={accept}>{t('acceptImport')}</button>
  </footer>
</dialog>

<style>
  dialog { width: 540px; max-height: calc(100% - 48px); padding: 0; border: 1px solid var(--line); border-radius: 14px; background: var(--bg); color: var(--ink); overflow: hidden; }
  dialog[open] { display: flex; flex-direction: column; }
  dialog:modal { overscroll-behavior: contain; }
  dialog::backdrop { overflow: hidden; overscroll-behavior: contain; background: rgb(0 0 0 / 0.5); }
  header { padding: 18px 20px 14px; border-bottom: 1px solid var(--line); }
  h1 { font-size: 16px; font-weight: 650; }
  .content { flex: 1; overflow-y: auto; padding: 0 20px 18px; }
  h2 { margin: 18px 0 8px 2px; font-size: 12px; font-weight: 600; color: var(--muted); }
  ul { list-style: none; }
  li img { flex: none; }
  .name { flex: 1; }
  .name > p:first-child { font-weight: 600; }
  .content > .hint { margin: 8px 2px 0; }
  .removed { margin-left: 2px; font-weight: 600; }
  .status { display: flex; flex: none; align-items: center; gap: 5px; font-size: 12px; color: var(--added); }
  .status.missing { color: var(--accent-ink); }
  dl, dd { margin: 0; }
  dl .line { min-height: 38px; padding-block: 7px; }
  dd { display: flex; gap: 12px; text-align: right; }
  strong { font-weight: 500; }
  .changed { color: var(--accent-ink); font-weight: 600; }
  footer { display: flex; align-items: center; gap: 8px; padding: 12px 20px; border-top: 1px solid var(--line); background: var(--panel); }
  .error { flex: 1; color: var(--danger); }
  footer .button { flex: none; }
</style>
