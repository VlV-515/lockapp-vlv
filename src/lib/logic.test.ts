import { describe, expect, it } from 'vitest';
import { asPane, asView, complaint, nextTab, palette, translate } from './logic';
import texts from './texts.json';

describe('texts', () => {
  it('exist in both languages', () => {
    expect(Object.keys(texts.spanishMexico).sort()).toEqual(Object.keys(texts.english).sort());
    expect(translate('spanishMexico', 'iconGrid')).toBe('Cuadrícula');
  });
});

describe('palette', () => {
  it('follows macOS only when asked', () => {
    expect(palette('system', true)).toBe('light');
    expect(palette('system', false)).toBe('dark');
    expect(palette('dark', true)).toBe('dark');
    expect(palette('light', false)).toBe('light');
  });
});

describe('windows', () => {
  it('come from the hash', () => {
    expect(['#menu', '#lock', '#about', ''].map(asView)).toEqual(['menu', 'lock', 'preferences', 'preferences']);
    expect(asPane('about')).toBe('about');
    expect(asPane('anything')).toBe('general');
  });
});

describe('complaint', () => {
  it('explains each answer', () => {
    expect((['right', 'wrong', 'denied'] as const).map(complaint)).toEqual([null, 'wrongPassword', 'keychainDenied']);
  });
});

describe('nextTab', () => {
  it('wraps around and ignores other keys', () => {
    const tabs = ['a', 'b', 'c'];
    expect(nextTab(tabs, 'c', 'ArrowDown')).toBe('a');
    expect(nextTab(tabs, 'a', 'ArrowUp')).toBe('c');
    expect(nextTab(tabs, 'a', 'Enter')).toBeNull();
  });
});
