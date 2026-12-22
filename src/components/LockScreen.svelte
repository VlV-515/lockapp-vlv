<script lang="ts">
  import { app, t } from '../lib/app.svelte';
  import type { State } from '../lib/types';
  import PasswordForm from './PasswordForm.svelte';

  const { state: _ }: { state: State } = $props();
  const KEYS = [
    ['⇧', 'Shift'],
    ['⌥', 'Option'],
    ['⌘', 'Command'],
    ['⎋', 'Esc'],
  ];
</script>

<main>
  {#key app.round}
    <PasswordForm title={t('lockedTitle')} hint={t('lockedHint')} submit={t('unlock')} size={132} notice={app.stillOpen ? t('stillOpen') : ''} />
  {/key}
  <p class="keys muted" aria-label={t('shortcutHint')}>
    {#each KEYS as [symbol, name] (name)}<kbd><span>{symbol}</span>{name}</kbd>{/each}
    {t('toCloseApp')}
  </p>
</main>

<style>
  main { display: grid; place-items: center; height: 100%; background: var(--bg); }
  .keys { position: absolute; inset: auto 0 44px; display: flex; align-items: center; justify-content: center; gap: 6px; }
  kbd { display: inline-flex; align-items: center; gap: 5px; height: 26px; padding: 0 9px; border: 1px solid var(--line); border-radius: 7px; background: var(--key); box-shadow: 0 2px 0 var(--key-edge); color: var(--ink); font: inherit; font-size: 12px; }
  kbd span { color: var(--accent-ink); }
  kbd:last-of-type { margin-right: 6px; }
</style>
