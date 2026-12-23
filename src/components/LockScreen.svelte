<script lang="ts">
  import { app, t } from '../lib/app.svelte';
  import type { State } from '../lib/types';
  import PasswordForm from './PasswordForm.svelte';

  const { state: _ }: { state: State } = $props();
</script>

<main>
  {#key app.round}
    <PasswordForm notice={app.stillOpen ? t('stillOpen') : ''} />
  {/key}
</main>

<style>
  main { display: grid; place-items: center; height: 100%; background: var(--bg); }
</style>
