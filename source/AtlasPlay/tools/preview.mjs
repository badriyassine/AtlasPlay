// AtlasPlay · Node 24. Produce a double-click preview from the same typed panels used by the game.
import { stripTypeScriptTypes } from 'node:module'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
process.chdir(fileURLToPath(new URL('..', import.meta.url)))
const read = (path) => readFileSync(path, 'utf8')
const cabin = (part) => read('ui/src/cabin/' + part)
const modules = ['atlas/radio', 'atlas/panels', 'atlas/truck', 'atlas/services', 'state/appearance', '../shared/icons']
const js = modules.map((path) => stripTypeScriptTypes(cabin(path + '.ts')).replace(/^import .*$/gm, '').replace(/^export /gm, '')).join('\n')
const styles = ['shell/shell.css', 'shell/transitions.css', 'home/home.css', 'apps/apps.css', 'atlas/atlas.css'].map(cabin).join('\n')
const external = process.argv.includes('--external')
const media = {}
const include = (path) => {
  const file = 'ui/public' + path
  const buffer = readFileSync(file)
  const type = path.endsWith('.webp') ? 'image/webp' : path.endsWith('.svg') ? 'image/svg+xml' : path.endsWith('.png') ? 'image/png' : 'image/jpeg'
  media[path] = external ? './' + file : 'data:' + type + ';base64,' + buffer.toString('base64')
}
for (const mode of ['light','dark']) {
  for (const app of ['radio','maps','safari','youtube','spotify','deezer','netflix','settings','youtube-music','weather']) {
    include('/icons/westplay/' + app + '.' + mode + '.svg')
  }
  for (const file of ['scania.png','silk.jpg']) {
    include('/wallpapers/' + (mode === 'dark' ? file.replace('.', '.dark.') : file))
  }
}
for (const name of readdirSync('ui/public/wallpapers/trucks')) include('/wallpapers/trucks/'+ name)
include('/icons/atlas.svg')
include('/icons/atlas-grid.svg')
const page = read('tools/preview.template.html')
  .replace('/*STYLES*/', () => styles)
  .replace('/*SOURCES*/', () => js)
  .replace('/*MEDIA*/', () => JSON.stringify(media))
writeFileSync(process.argv.find(s=>s.endsWith('.html')) || 'AtlasPlay-Preview.html', page)
