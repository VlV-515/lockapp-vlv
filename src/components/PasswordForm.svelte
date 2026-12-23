<script lang="ts">
  import { actions, t, view } from '../lib/app.svelte';
  import { complaint, type TextKey } from '../lib/logic';

  interface Props {
    /** A message from outside, shown until the next try. */
    notice?: string;
  }
  const { notice = '' }: Props = $props();

  let password = $state('');
  let problem = $state<TextKey | null>(null);
  let shaking = $state(false);
  let waiting = $state(false);
  let field = $state<HTMLInputElement>()!;

  // A wrong password only turns the field red. What needs an explanation goes below it.
  const wrong = $derived(problem === 'wrongPassword');
  const message = $derived(problem ? t(problem) : notice);

  $effect(() => field.focus());

  async function onsubmit(event: SubmitEvent) {
    event.preventDefault();
    if (waiting) return;
    waiting = true;
    shaking = false;
    const typed = password;
    password = '';
    problem = complaint(await actions.unlock(typed));
    waiting = false;
    shaking = problem !== null;
    // The right password already removed the form.
    field?.focus();
  }
</script>

<!-- The page has one thing to type in, so any click gives it the keyboard. -->
<svelte:window onfocus={() => field.focus()} onclick={() => field.focus()} />

<form class={{ large: view === 'lock' }} {onsubmit}>
  <input
    class={{ wrong: problem, shaking }}
    type="password"
    aria-label={t('password')}
    autocomplete="off"
    aria-invalid={problem !== null}
    aria-describedby="message"
    bind:value={password}
    bind:this={field}
  />
  <p id="message" class={{ hidden: wrong || !message }} role="alert">{message}</p>
</form>

<style>
  form { position: relative; width: 100%; text-align: center; }
  input { display: block; width: 100%; height: 38px; padding: 0 16px; border: 1px solid var(--line); border-radius: 19px; outline: 0; background: var(--panel); text-align: center; -webkit-user-select: text; user-select: text; }
  input:focus { border-color: var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent); }
  input.wrong { border-color: var(--danger); }
  p { margin-top: 10px; color: var(--danger); font-weight: 500; }
  /* Still read aloud. */
  .hidden { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }

  .large { width: 300px; }
  .large input { height: 46px; padding: 0 20px; border-radius: 23px; font-size: 15px; }
  /* Out of the flow, so the field stays in the middle. */
  .large p:not(.hidden) { position: absolute; top: 100%; left: 50%; width: 420px; margin-top: 16px; transform: translateX(-50%); font-size: 14px; }

  @media (prefers-reduced-motion: no-preference) {
    .shaking { animation: shake 0.35s linear; }
    @keyframes shake {
      20%, 60% { transform: translateX(-6px); }
      40%, 80% { transform: translateX(6px); }
    }
  }
</style>
