import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { start, view } from './lib/app.svelte';

document.documentElement.dataset.view = view;

// The web view menu only offers "Reload". Text fields keep theirs, for copy and paste.
window.addEventListener('contextmenu', (event) => {
  if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
});

void start();

export default mount(App, { target: document.getElementById('app')! });
