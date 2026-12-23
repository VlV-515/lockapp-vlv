<script lang="ts">
  import { CircleCheck } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';
  import type { Preview, State } from '../lib/types';
  import BackupReview from './BackupReview.svelte';

  const { state: _ }: { state: State } = $props();
  let saved = $state('');
  let exportProblem = $state('');
  let chosen = $state('');
  let password = $state('');
  let preview = $state<Preview | null>(null);
  let importProblem = $state('');
  let restored = $state(false);
  let waiting = $state(false);

  async function save() {
    waiting = true;
    saved = '';
    const answer = await actions.exportBackup();
    saved = answer.value ?? '';
    exportProblem = answer.problem;
    waiting = false;
  }

  async function choose() {
    waiting = true;
    restored = false;
    password = '';
    const answer = await actions.chooseBackup();
    chosen = answer.value ?? '';
    importProblem = answer.problem;
    waiting = false;
  }

  async function onsubmit(event: SubmitEvent) {
    event.preventDefault();
    waiting = true;
    const answer = await actions.openBackup(password);
    preview = answer.value;
    importProblem = answer.problem;
    waiting = false;
    password = '';
  }

  function onimported() {
    preview = null;
    chosen = '';
    restored = true;
  }

  function cancel() {
    void actions.cancelBackup();
    preview = null;
    chosen = '';
    password = '';
    importProblem = '';
  }

  const focus = (field: HTMLInputElement) => field.focus();
</script>

<section class="group">
  <h2>{t('exportBackup')}</h2>
  <div class="card body">
    <p class="muted">{t('exportHint')}</p>
    <div class="end">
      <p class="message" role="status">
        {#if exportProblem}<span class="error">{exportProblem}</span>{:else if saved}<CircleCheck size={16} /><span>{t('backupSaved')} {saved}</span>{/if}
      </p>
      <button class="button primary" disabled={waiting} onclick={save}>{t('exportBackup')}</button>
    </div>
  </div>
</section>

<section class="group">
  <h2>{t('importBackup')}</h2>
  <form class="card body" {onsubmit}>
    <p class="muted">{t('importHint')}</p>
    {#if chosen}
      <p class="cut">{chosen}</p>
      <label>{t('backupPassword')}<input class="field" type="password" autocomplete="off" bind:value={password} {@attach focus} /></label>
    {/if}
    <div class="end">
      <p class="message" role="status">
        {#if importProblem}<span class="error">{importProblem}</span>{:else if restored}<CircleCheck size={16} />{t('backupRestored')}{/if}
      </p>
      {#if chosen}
        <div class="buttons">
          <button type="button" class="button" disabled={waiting} onclick={cancel}>{t('cancel')}</button>
          <button class="button primary" disabled={waiting || !password}>{t('continue')}</button>
        </div>
      {:else}
        <button type="button" class="button" disabled={waiting} onclick={choose}>{t('importBackup')}</button>
      {/if}
    </div>
  </form>
</section>

{#if preview}<BackupReview {preview} {onimported} oncancel={cancel} />{/if}

<style>
  .body { display: grid; gap: 14px; padding: 14px; }
  label { display: grid; gap: 5px; font-weight: 500; }
  .end { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .buttons { display: flex; flex: none; gap: 8px; }
  .end > .button { flex: none; }
  .message { display: flex; align-items: center; gap: 7px; }
  .message :global(svg) { flex: none; color: var(--added); }
  .error { color: var(--danger); }
</style>
