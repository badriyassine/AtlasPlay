// AtlasPlay · The same views run in the in-cab app and in the no-install preview.
// Every variable label is placed as text, including mod truck names received from the game.
import type { TruckInfo } from '../../shared/host'
import { radio, stations } from './radio'

export const quickApps = ['youtubeWeb', 'spotify', 'deezer', 'netflix', 'radio', 'maps', 'safari', 'all'] as const
export type QuickApp = (typeof quickApps)[number]
export type QuickTile = { id: QuickApp; name: string; icon: string }

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text?: string) {
  const node = document.createElement(tag)
  node.className = cls
  if (text !== undefined) node.textContent = text
  return node
}

function button(cls: string, label: string, run: () => void) {
  const node = el('button', cls)
  node.type = 'button'
  node.setAttribute('aria-label', label)
  node.onclick = run
  return node
}

export function makeHome(root: HTMLElement, truck: TruckInfo | null, tiles: QuickTile[], launch: (id: QuickApp) => void) {
  const brand = truck?.brand || truck?.brandId || 'AtlasPlay'
  const title = el('div', 'ap-title')
  const line = el('div', 'ap-mark', 'ATLASPLAY')
  const name = el('h1', 'ap-brand', brand)
  const model = truck?.name || ''
  const detail = model.toLowerCase().startsWith(brand.toLowerCase()) ? model.slice(brand.length).replace(/^[\s._-]+/, '') : model
  title.append(line, name)
  if (detail) title.append(el('div', 'ap-model', detail.replaceAll('_', ' ')))
  const grid = el('nav', 'ap-grid')
  for (const tile of tiles) {
    const btn = button('ap-tile', tile.name, () => launch(tile.id))
    btn.dataset.app = tile.id
    const img = el('img', 'ap-icon')
    img.alt = ''
    img.src = tile.icon
    btn.append(img, el('span', 'ap-name', tile.name))
    grid.append(btn)
  }
  root.replaceChildren(title, grid)
}

const paths = {
  prev: 'M4 4h2v16H4zm16 0L8 12l12 8Z',
  next: 'M18 4h2v16h-2zM4 4l12 8-12 8Z',
  play: 'M6 3.8a1 1 0 0 1 1.6-.8L21 11.2a1 1 0 0 1 0 1.6L7.6 21A1 1 0 0 1 6 20Z',
  stop: 'M5 5h14v14H5z',
}
function glyph(id: keyof typeof paths) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('aria-hidden', 'true')
  const path = document.createElementNS(svg.namespaceURI, 'path')
  path.setAttribute('d', paths[id])
  path.setAttribute('fill', 'currentColor')
  svg.append(path)
  return svg
}

export function mountRadio(root: HTMLElement, locale: string) {
  const fr = locale.startsWith('fr')
  const labels = fr
    ? { live: 'En direct', idle: 'À l’arrêt', loading: 'Connexion…', error: 'Indisponible · Réessayer',
        play: 'Écouter', stop: 'Arrêter', next: 'Station suivante', prev: 'Station précédente', list: 'Stations' }
    : { live: 'Live', idle: 'Stopped', loading: 'Connecting…', error: 'Unavailable · Retry',
        play: 'Play', stop: 'Stop', next: 'Next station', prev: 'Previous station', list: 'Stations' }

  const card = el('div', 'ap-card')
  const status = el('div', 'ap-status')
  status.setAttribute('role', 'status')
  const name = el('h2', 'ap-station')
  const area = el('span', 'ap-area')
  const meter = el('div', 'ap-meter')
  meter.setAttribute('aria-hidden', 'true')
  for (let i = 0; i < 35; i++) {
    const bar = el('i', '')
    bar.style.height = Math.round(20 + 75 * Math.abs(Math.sin(i * 7.3) * Math.cos(i * 1.9))) + '%'
    bar.style.animationDelay = -(i * 0.253) + 's'
    meter.append(bar)
  }
  const controls = el('div', 'ap-controls')
  const prev = button('ap-skip', labels.prev, () => radio.skip(-1))
  const next = button('ap-skip', labels.next, () => radio.skip(1))
  prev.append(glyph('prev')); next.append(glyph('next'))
  const toggle = button('ap-toggle', labels.play, radio.toggle)
  controls.append(prev, toggle, next)
  const row = el('div', 'ap-level')
  const decrease = button('ap-level-step', 'Volume −', () => radio.setVolume(radio.volume() - 0.05))
  const increase = button('ap-level-step', 'Volume +', () => radio.setVolume(radio.volume() + 0.05))
  decrease.textContent = '−'; increase.textContent = '+'
  const slider = el('input', 'ap-volume')
  slider.type = 'range'; slider.min = '0'; slider.max = '100'; slider.step = '1'
  slider.setAttribute('aria-label', 'Volume')
  slider.dataset.ownDrag = ''
  slider.oninput = () => radio.setVolume(Number(slider.value) / 100)
  const amount = el('span', 'ap-percent')
  row.append(decrease, slider, increase, amount)
  card.append(status, meter, name, area, controls, row)
  const list = el('div', 'ap-stations')
  list.append(el('h2', 'ap-list-title', labels.list))
  const buttons = stations.map((s, index) => {
    const btn = button('ap-preset', s.name, () => radio.tune(index))
    btn.append(el('span', 'ap-number', String(index + 1).padStart(2, '0')), el('span', 'ap-preset-name', s.name))
    list.append(btn)
    return btn
  })
  root.replaceChildren(card, list)
  let current = -1
  function render() {
    const state = radio.get()
    const station = stations[state.index]
    root.dataset.status = state.status
    status.textContent = state.status === 'playing' ? labels.live : labels[state.status]
    name.textContent = station.name
    area.textContent = [station.area, radio.output()].filter(Boolean).join(' · ')
    const on = radio.playingHere()
    toggle.setAttribute('aria-label', on ? labels.stop : labels.play)
    toggle.replaceChildren(glyph(on ? 'stop' : 'play'))
    slider.value = String(Math.round(state.volume * 100))
    amount.textContent = slider.value + '%'
    if (current !== state.index) {
      current = state.index
      buttons[current].scrollIntoView?.({ block: 'nearest' })
    }
    buttons.forEach((b, i) => b.setAttribute('aria-pressed', String(i === state.index)))
  }
  render()
  return radio.subscribe(render)
}
