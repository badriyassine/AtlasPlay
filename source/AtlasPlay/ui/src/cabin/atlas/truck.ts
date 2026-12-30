// AtlasPlay · 2026-12-29. Match complete brand tokens so that e.g. "man" never matches "Freightman".
import type { TruckInfo } from '../../shared/host'
import type { Wallpaper } from '../wallpapers'

export const SCANIA: Wallpaper = {
  id: 'atlas-scania', name: 'Scania • N1',
  variants: { light: '/wallpapers/scania.png', dark: '/wallpapers/scania.dark.png' },
}

// Choose only the artwork in use. Never preload a garage full of screen bitmaps.
export const models = [
  'daf.2021',
  'daf.xd',
  'daf.xf',
  'daf.xf_electric',
  'daf.xf_euro6',
  'freightliner.cascadia2019',
  'freightliner.cascadia2024',
  'international.9900i',
  'international.lonestar',
  'international.lt',
  'iveco.hiway',
  'iveco.stralis',
  'iveco.sway',
  'kenworth.t680',
  'kenworth.t680_2022',
  'kenworth.w900',
  'mack.anthem',
  'mack.pinnacle',
  'man.lions_24',
  'man.tgx',
  'man.tgx_2020',
  'man.tgx_euro6',
  'mercedes.actros',
  'mercedes.actros2014',
  'mercedes.travego',
  'peterbilt.389',
  'peterbilt.579',
  'renault.etech_t',
  'renault.magnum',
  'renault.premium',
  'renault.t',
  'scania.r',
  'scania.r_2016',
  'scania.s_2024e',
  'scania.streamline',
  'scania.touring_23',
  'volvo.9700_23',
  'volvo.fh16',
  'volvo.fh16_2012',
  'volvo.fh_2021',
  'volvo.fh_2024',
  'volvo.vnl',
  'volvo.vnl2018',
  'volvo.vnl2025',
  'volvo.vnr_e',
  'westernstar.49x',
  'westernstar.5700xe',
  'westernstar.57x',
]
const defaults: Record<string, string> = {
  scania: 'scania.s_2016', volvo: 'volvo.fh_2024', daf: 'daf.2021', man: 'man.tgx_2020',
  iveco: 'iveco.sway', renault: 'renault.t', mercedes: 'mercedes.actros2014', peterbilt: 'peterbilt.579',
  kenworth: 'kenworth.t680_2022', international: 'international.lt', freightliner: 'freightliner.cascadia2024',
  westernstar: 'westernstar.57x', mack: 'mack.anthem',
}
const normalize = (value = '') => value.toLowerCase().replace(/[^a-z0-9]/g, '')
const aliases = new Map(Object.entries({
  volvofh2012: 'volvo.fh16_2012', volvofhaero: 'volvo.fh_2024', volvofh2024: 'volvo.fh_2024',
  dafxg: 'daf.2021', dafxgplus: 'daf.2021', dafnewxf: 'daf.2021', dafxf105: 'daf.xf',
  scania5s: 'scania.s_2016', scaniarng: 'scania.r_2016', mancoach: 'man.lions_24',
  mercedesactrosmp5: 'mercedes.actros2014', mercedesactrosmp4: 'mercedes.actros2014', t16shd: 'mercedes.travego',
  freightlinercascadia: 'freightliner.cascadia2019', westernstar5700: 'westernstar.5700xe',
  renaulttruckst: 'renault.t', volvofh5: 'volvo.fh_2021', volvofh6: 'volvo.fh_2024',
}))
for (const model of [...models,'scania.s_2016']) aliases.set(normalize(model),model)

export function brandKey(truck: TruckInfo | null): string {
  if (!truck) return ''
  const words = [truck.brandId, truck.brand, truck.id].join(' ').toLowerCase().split(/[^a-z0-9]+/)
  if (words.includes('western') && words.includes('star')) return 'westernstar'
  if (words.includes('t16shd') || words.includes('mercedesbenz')) return 'mercedes'
  return Object.keys(defaults).find((make) => words.includes(make)) ?? normalize(truck.brandId || truck.brand)
}

export function matchedWallpaper(truck: TruckInfo | null, choices: Wallpaper[]): Wallpaper | null {
  if (!truck) return null
  const brand = brandKey(truck)
  const id = normalize((truck.id ?? '').replace(/^vehicle[._-]/i,''))
  const name = normalize(truck.name)
  const named = name.startsWith(brand) ? name : brand + name
  const model = aliases.get(id) ?? aliases.get(brand + id) ?? aliases.get(named)
  const custom = choices.filter(w => w.id.startsWith('custom:'))
  for (const key of [id, named, normalize(model), name, brand]) {
    const item = key && custom.find(w => normalize(w.name.replace(/\.(png|webp|jpe?g|bmp|svg)$/i,'')) === key)
    if (item) return item
  }
  const file = model ?? (Object.hasOwn(defaults, brand) ? defaults[brand] : null)
  if (!file) return null
  if (file === 'scania.s_2016') return SCANIA
  const src = '/wallpapers/trucks/' + file + '.webp'
  return { id: 'atlas-' + file, name: truck.name || file, variants: {light: src, dark: src} }
}
