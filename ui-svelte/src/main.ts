import { mount } from 'svelte';
import '../../styles-scss/scss/main.scss';
import App from './App.svelte';

const target = document.getElementById('app');
if (target) {
  mount(App, { target });
}
