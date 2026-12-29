import { describe, expect, it } from 'bun:test';
import { createI18n } from '../src/i18n.ts';
import { getEnabledWidgets, WIDGET_REGISTRY } from '../src/widgets.ts';
import { WIDGET_NAMES } from '../src/types.ts';

describe('createI18n', () => {
  const fallback = { 'app.name': 'HyprlandCypher', 'bar.settings': 'Settings' };

  it('returns translated values', () => {
    const i18n = createI18n({ 'app.name': 'HyprlandCypher', 'bar.settings': 'Paramètres' }, fallback);
    expect(i18n.t('bar.settings')).toBe('Paramètres');
    expect(i18n.has('bar.settings')).toBe(true);
  });

  it('falls back to English, then to the caller fallback, then to the key', () => {
    const i18n = createI18n({}, fallback);
    expect(i18n.t('bar.settings')).toBe('Settings');
    expect(i18n.t('missing.key', 'Custom')).toBe('Custom');
    expect(i18n.t('missing.key')).toBe('missing.key');
    expect(i18n.has('bar.settings')).toBe(false);
  });

  it('refuses unsafe translation values and uses the fallback instead', () => {
    const i18n = createI18n({ 'bar.settings': '<script>alert(1)</script>', 'app.name': 'javascript:alert(1)' }, fallback);
    expect(i18n.t('bar.settings')).toBe('Settings');
    expect(i18n.t('app.name')).toBe('HyprlandCypher');
    expect(i18n.t('x', '<b>bad</b>')).toBe('x');
  });

  it('trims values', () => {
    const i18n = createI18n({ 'bar.settings': '  Réglages  ' }, fallback);
    expect(i18n.t('bar.settings')).toBe('Réglages');
  });
});

describe('widget registry', () => {
  it('covers every widget name', () => {
    expect(Object.keys(WIDGET_REGISTRY).sort()).toEqual([...WIDGET_NAMES].sort());
    for (const name of WIDGET_NAMES) {
      const def = WIDGET_REGISTRY[name];
      expect(def.id).toBe(name);
      expect(def.labelKey).toBe(`widget.${name}`);
      expect(def.description.length).toBeGreaterThan(10);
      expect(def.defaultSize.w).toBeGreaterThan(0);
      expect(def.defaultSize.h).toBeGreaterThan(0);
    }
  });

  it('filters enabled widgets', () => {
    const enabled = getEnabledWidgets({ fastfetch: true, clock: false, cava: true, btop: false, matrix: true });
    expect(enabled.map((w) => w.id)).toEqual(['fastfetch', 'cava', 'matrix']);
    expect(getEnabledWidgets({})).toEqual([]);
  });

  it('defaults match the documented set', () => {
    expect(WIDGET_REGISTRY.fastfetch.defaultEnabled).toBe(true);
    expect(WIDGET_REGISTRY.clock.defaultEnabled).toBe(true);
    expect(WIDGET_REGISTRY.cava.defaultEnabled).toBe(true);
    expect(WIDGET_REGISTRY.btop.defaultEnabled).toBe(true);
    expect(WIDGET_REGISTRY.matrix.defaultEnabled).toBe(false);
  });
});
