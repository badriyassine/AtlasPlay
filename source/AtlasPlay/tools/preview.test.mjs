// Exercise the exported document's real handlers offline. Layout and live streams require a browser.
import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { runInNewContext } from 'node:vm'

class Element {
  children = []
  dataset = {}
  style = {}
  textContent = ''
  constructor(tag) {this.tag=tag}
  append(...nodes){this.children.push(...nodes)}
  replaceChildren(...nodes){this.children=nodes}
  setAttribute(key,value){this[key]=value}
  all(){return [this,...this.children.flatMap(node=>node.all())]}
}
const page=readFileSync(process.env.ATLAS_PREVIEW || new URL('../AtlasPlay-Preview.html',import.meta.url),'utf8')
const script=page.split('<script>')[1].split('</script>')[0]
function mount(storage=new Map()){
  const nodes = new Map(Array.from(page.matchAll(/<([a-z]+) [^>]*?\bid="(\w+)"/g), ([_,tag,id])=>[id,new Element(tag)]))
  const get=id=>nodes.get(id)
  get('truck').value='scania'
  const panel=get('panel')
  const byClass=cls=>panel.all().filter(n=>n.className===cls)
  const click=id=>panel.all().find(n=>n.dataset.app===id).onclick()
  const opened=[]
  const media=[]
  runInNewContext(script,{
    navigator:{language:'en'}, URL,
    window:{open:(url,target,flags)=>opened.push([url,target,flags])},
    document:{getElementById:get,createElement:tag=>new Element(tag),createElementNS:(_,tag)=>new Element(tag)},
    localStorage:{getItem:k=>storage.get(k),setItem:(k,v)=>storage.set(k,v)},
    setInterval(){}, setTimeout(){}, clearTimeout(){}, ResizeObserver:class{observe(){}},
    Audio:class {
      constructor(){media.push(this)}
      play(){return Promise.resolve()}
      pause(){this.paused=true}
      removeAttribute(key){delete this[key]}
      load(){}
    },
  })
  return {get,panel,byClass,click,opened,media}
}

test('preview switches trucks, paints both Scania variants, keeps theme on reload and supplies icons',()=>{
  const storage=new Map()
  const {get,byClass}=mount(storage)
  assert.equal(get('photo').dataset.source,'/wallpapers/scania.dark.png')
  assert.ok(get('photo').src.length>25)
  assert.equal(byClass('ap-icon').length,8)
  for(const icon of byClass('ap-icon')) assert.ok(icon.src.length>20)
  get('theme').onclick()
  assert.equal(get('photo').dataset.source,'/wallpapers/scania.png')
  assert.equal(mount(storage).get('photo').dataset.source,'/wallpapers/scania.png')
  get('truck').value='volvo'
  get('truck').onchange()
  assert.equal(byClass('ap-brand')[0].textContent,'Volvo')
  assert.equal(get('photo').dataset.source,'/wallpapers/trucks/volvo.fh_2024.webp')
})
test('preview radio, error feedback, volume and navigation run offline',()=>{
  const {get,byClass,click,media}=mount()
  click('radio')
  assert.equal(byClass('ap-preset').length,23)
  assert.equal(media.length,0)
  byClass('ap-preset')[3].onclick()
  media[0].onplaying()
  assert.equal(byClass('ap-station')[0].textContent,'Radio Plus')
  assert.equal(byClass('ap-status')[0].textContent,'Live')
  byClass('ap-level-step')[0].onclick()
  assert.equal(byClass('ap-percent')[0].textContent,'55%')
  get('home').onclick()
  assert.equal(media[0].paused,undefined)
  click('radio')
  media[0].onerror()
  assert.notEqual(media[1].src,media[0].src)
  for(let i=1;i<=4;i++)media[i].onerror()
  assert.ok(byClass('ap-status')[0].textContent.includes('Retry'))
  get('reset').onclick()
  click('all')
  assert.ok(byClass('group')[0].children.length >= 6)
})
test('web preview opens the official pages in isolated tabs',()=>{
  const {click,opened}=mount()
  for(const id of ['spotify','youtubeWeb','deezer','netflix'])click(id)
  assert.deepEqual(opened.map(url=>url[0]),['https://open.spotify.com/','https://www.youtube.com/','https://www.deezer.com/','https://www.netflix.com/'])
  assert.ok(opened.every(([,target,flags])=>target==='_blank'&&flags.includes('noopener')))
})
