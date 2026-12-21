import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { PALETTE_PRESETS } from '../src/palette.ts'

const css = file => readFileSync(new URL('../src/' + file, import.meta.url), 'utf8')
const rgb = hex => hex.match(/[a-f0-9]{2}/gi).map(pair => parseInt(pair, 16) / 255)
const mix = (a, b, weight) => a.map((channel, i) => channel * weight + b[i] * (1 - weight))

function luminance(rgb) {
  const [r, g, b] = rgb.map(c => c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

function readable(label, foreground, background) {
  const a = luminance(foreground)
  const b = luminance(background)
  const contrast = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
  assert.ok(contrast >= 4.5, label + ' contrast ' + contrast.toFixed(2))
}

test('theme defaults keep descriptions and warnings readable on their actual surfaces', () => {
  const themes = css('theme.css')
  for (const { id, tokens } of PALETTE_PRESETS) {
    const rules = themes.split(`[data-theme="${id}"] {`)[1].split('}')[0]
    for (const [key, value] of Object.entries(tokens)) assert.ok(rules.includes(`--${key}: ${value};`), id + ' ' + key)
    const page = mix(rgb(tokens['bg-elevated']), rgb(tokens.surface), 0.82)
    const muted = rgb(tokens['fg-muted'])
    const warn = rgb(tokens.warn)
    readable(id + ' page', muted, page)
    readable(id + ' raised', muted, rgb(tokens.surface))
    readable(id + ' log', warn, rgb(tokens.bg))
    readable(id + ' experimental', warn, mix(warn, page, 0.09))
    // Hovered log rows sit on the surface token.
    readable(id + ' log hover warning', warn, rgb(tokens.surface))
    readable(id + ' log error', rgb(tokens.danger), rgb(tokens.bg))
    readable(id + ' log hover error', rgb(tokens.danger), rgb(tokens.surface))
  }
})

test('social rail links keep readable icons on their resting and hover surfaces', () => {
  const shell = css('shell.css')
  const link = shell.split('\n.rail-link {')[1].split('}')[0]
  assert.match(link, /color: var\(--fg-muted\);/)
  const hover = shell.split('\n.rail-link:hover {')[1].split('}')[0]
  assert.match(hover, /color: var\(--accent\);/)
  for (const { id, tokens } of PALETTE_PRESETS) {
    // Resting icons are text-like ink: full 4.5:1 against the button surface
    // (the same pairing the theme test above already proves for page text).
    readable(id + ' social resting', rgb(tokens['fg-muted']), rgb(tokens.surface))
    // Hover icons are graphical accents: 3:1 against the raised surface.
    const a = luminance(rgb(tokens.accent))
    const b = luminance(rgb(tokens['surface-hover']))
    const contrast = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
    assert.ok(contrast >= 3, id + ' social hover contrast ' + contrast.toFixed(2))
  }
})
