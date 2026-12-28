import { expect, it } from 'vitest';
import { labelFor } from './label';

const HOME = { instanceKey: 'https://dawarich.example.com', label: 'Home' };

it('R-261: a new key for a known address keeps the name of the account, and a typed name wins', () => {
  for (const baseUrl of ['https://dawarich.example.com', ' https://Dawarich.example.com:443/ ']) expect(labelFor({ label: ' ', baseUrl }, [HOME])).toBe('Home');
  expect(labelFor({ label: ' Cabin ', baseUrl: HOME.instanceKey }, [HOME])).toBe('Cabin');
  for (const baseUrl of ['https://other.example.com', 'http://dawarich.example.com', 'no address']) expect(labelFor({ label: '', baseUrl }, [HOME])).toBe('Dawarich');
});
