import { mount } from 'svelte';
import '../../src/styles/global.css';
import './frame.css';
import Fixture from './Fixture.svelte';

mount(Fixture, { target: document.body, props: { variant: location.hash.slice(1) } });
export { selfTest } from './self-test';
