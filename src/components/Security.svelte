<script lang="ts">
  import { CircleCheck } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';
  import type { TextKey } from '../lib/logic';
  import type { State } from '../lib/types';

  const { state: _ }: { state: State } = $props();
  let password = $state('');
  let confirmation = $state('');
  let problem = $state('');
  let done = $state<TextKey | null>(null);
  let waiting = $state(false);

  async function apply(change: Promise<string>, message: TextKey) {
    waiting = true;
    done = null;
    problem = await change;
    waiting = false;
    if (problem) return;
    done = message;
    password = '';
    confirmation = '';
  }

  function onsubmit(event: SubmitEvent) {
    event.preventDefault();
    void apply(actions.savePassword(password, confirmation), 'passwordSaved');
  }
</script>

<section class="group">
  <h2>{t('masterPassword')}</h2>
  <form class="card" {onsubmit}>
    <p class="muted">{t('passwordHint')}</p>
    <label>{t('newPassword')}<input class="field" type="password" autocomplete="new-password" bind:value={password} /></label>
    <label>{t('confirmPassword')}<input class="field" type="password" autocomplete="new-password" bind:value={confirmation} /></label>
    <div class="end">
      <p class="message" role="status">
        {#if problem}<span class="error">{problem}</span>{:else if done}<CircleCheck size={16} />{t(done)}{/if}
      </p>
      <button class="button primary" disabled={waiting}>{t('savePassword')}</button>
    </div>
  </form>
</section>

<section class="group">
  <div class="card line">
    <p class="muted">{t('resetHint')}</p>
    <button class="button" disabled={waiting} onclick={() => apply(actions.resetPassword(), 'passwordReset')}>{t('resetPassword')}</button>
  </div>
</section>

<style>
  form { display: grid; gap: 14px; padding: 14px; }
  label { display: grid; gap: 5px; font-weight: 500; }
  .end { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .message { display: flex; align-items: center; gap: 7px; }
  .message :global(svg) { color: var(--added); }
  .error { color: var(--danger); }
</style>
