/**
 * Widget registry: metadata shared by the daemon, the UI and the locale tooling.
 */

import type { WidgetName } from './types.ts';

export interface WidgetDefinition {
  id: WidgetName;
  labelKey: string;
  description: string;
  defaultEnabled: boolean;
  defaultSize: { w: number; h: number };
}

export const WIDGET_REGISTRY: Record<WidgetName, WidgetDefinition> = {
  fastfetch: {
    id: 'fastfetch',
    labelKey: 'widget.fastfetch',
    description: 'System information card in the style of Fastfetch, with an optional custom image.',
    defaultEnabled: true,
    defaultSize: { w: 420, h: 300 },
  },
  clock: {
    id: 'clock',
    labelKey: 'widget.clock',
    description: 'Minimal clock with date and weekday.',
    defaultEnabled: true,
    defaultSize: { w: 220, h: 160 },
  },
  cava: {
    id: 'cava',
    labelKey: 'widget.cava',
    description: 'Audio visualizer bars in the style of Cava, driven by the system audio level.',
    defaultEnabled: true,
    defaultSize: { w: 420, h: 120 },
  },
  btop: {
    id: 'btop',
    labelKey: 'widget.btop',
    description: 'Compact CPU, RAM, GPU, temperature and network monitor in the style of btop.',
    defaultEnabled: true,
    defaultSize: { w: 420, h: 280 },
  },
  matrix: {
    id: 'matrix',
    labelKey: 'widget.matrix',
    description: 'Decorative Matrix-style rain animation on a canvas.',
    defaultEnabled: false,
    defaultSize: { w: 420, h: 240 },
  },
};

export function getWidgetDefinition(name: WidgetName): WidgetDefinition {
  return WIDGET_REGISTRY[name];
}

export function getEnabledWidgets(widgets: Partial<Record<WidgetName, boolean>>): WidgetDefinition[] {
  return (Object.keys(WIDGET_REGISTRY) as WidgetName[])
    .filter((name) => widgets[name] === true)
    .map((name) => WIDGET_REGISTRY[name]);
}
