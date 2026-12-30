// AtlasPlay 2026-12-29. Node 24, no game, accounts, network or packages needed.
import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { runInNewContext } from 'node:vm'
import { brandKey, matchedWallpaper, models, SCANIA } from '../ui/src/cabin/atlas/truck.ts'
import { resolveAppearance } from '../ui/src/cabin/state/appearance.ts'
import { matchesSite, sites } from '../ui/src/cabin/atlas/services.ts'
import { createRadio, stations } from '../ui/src/cabin/atlas/radio.ts'
import { oneAtATime } from '../ui/src/cabin/apps/oneAtATime.ts'
import { shownSource } from '../ui/src/cabin/dashboard/nowPlaying.ts'
import { isReleasedApp } from '../ui/src/cabin/state/apps.ts'
import { appIcon } from '../ui/src/shared/icons.ts'
const read = file => readFileSync(new URL('../' + file, import.meta.url),'utf8')
const truck = { brandId: 'scania', brand: 'Scania', id: 'vehicle.scania.s_2016', name: 'S' }

test('Scania, including mod identifiers, uses both bundled pictures and releases them on a truck change', () => {
  assert.equal(matchedWallpaper(truck, []), SCANIA)
  assert.equal(matchedWallpaper({brandId:'mod', id:'vehicle.SCANIA.pgr'}, []), SCANIA)
  assert.equal(matchedWallpaper({brandId:'volvo'}, [])?.id, 'atlas-volvo.fh_2024')
  assert.equal(matchedWallpaper(null, []), null)
  assert.equal(brandKey({brandId:'freightman'}), 'freightman')
  assert.notEqual(SCANIA.variants.light, SCANIA.variants.dark)
  for (const path of Object.values(SCANIA.variants)) {
    const bytes=readFileSync(new URL('../ui/public'+path,import.meta.url))
    assert.equal(bytes.subarray(1,4).toString(),'PNG')
    assert.ok(bytes.readUInt32BE(16) >= 1280 && bytes.readUInt32BE(20) >= 720)
  }
})
test('a personal wallpaper overrides the default only for its own make', () => {
  const own = {id:'custom:night',name:'ScAnIa.JPG', variants:{light:'mine'}}
  assert.equal(matchedWallpaper(truck,[own]),own)
  assert.equal(matchedWallpaper({brandId:'volvo'},[own])?.id,'atlas-volvo.fh_2024')
})
test('manual light and dark are independent of clock, power and headlights', () => {
  for (const gameTime of [null,0,660,1200]) for(const lowBeam of [true,false])
    for(const mode of ['light','dark']) assert.equal(resolveAppearance(mode,{gameTime,lowBeam}), mode)
  assert.equal(resolveAppearance('auto',{gameTime:660,lowBeam:false}), 'light')
  assert.equal(resolveAppearance('auto',{gameTime:660,lowBeam:true}), 'dark')
})
test('web players only reuse the correct desktop site', () => {
  for (const id of Object.keys(sites)) {
    assert.ok(matchesSite(id, sites[id]+'browse'))
    assert.ok(!matchesSite(id,sites[id].replace('https:', 'http:')))
    assert.ok(!matchesSite(id,sites[id].slice(0,-1)+'.example.org/'))
    assert.ok(!matchesSite(id,sites[id].slice(0,-1)+'@example.org/'))
    assert.ok(!matchesSite(id,'not a URL'))
  }
  assert.ok(!matchesSite('youtubeWeb','https://music.youtube.com/'))
  assert.ok(!matchesSite('deezer',sites.youtubeWeb))
})
test('all new apps can be launched with either icon style',()=>{
  for (const id of ['youtubeWeb','radio','deezer']) {
    assert.ok(isReleasedApp(id))
    for (const look of ['light','dark']) assert.match(read('ui/public'+appIcon(id,look)), /<svg/)
  }
  assert.equal(shownSource({radio:true},{radio:true},'spotify'),'radio')
})

function setup() {
  const refs=[]
  const player=createRadio(()=>{
    const audio={play:async()=>{},pause(){this.paused=true},removeAttribute(k){delete this[k]},load(){}}
    refs.push(audio)
    return audio
  })
  return {player,refs}
}
test('radio does not autoplay, clears old requests, ignores stale failures and wraps presets',()=>{
  assert.equal(new Set(stations.map(s=>s.id)).size,23)
  assert.ok(stations.every(s=>s.url.startsWith('https://')))
  const {player,refs}=setup()
  assert.equal(refs.length,0)
  player.tune(0)
  const late = refs[0].onerror
  assert.equal(player.get().status,'loading')
  refs[0].onplaying()
  assert.equal(player.get().status,'playing')
  player.skip(-1)
  assert.equal(refs[0].paused,true)
  assert.equal(refs[0].src,undefined)
  late()
  assert.equal(player.get().index,stations.length-1)
  assert.equal(player.get().status,'loading')
  player.skip(1)
  assert.equal(refs[2].src,stations[0].url)
  refs[2].onerror()
  assert.equal(player.get().status,'loading')
  refs[3].onerror()
  assert.equal(player.get().status,'error')
  assert.equal(player.playingHere(),false)
  player.toggle()
  refs[4].onplaying()
  player.toggle()
  assert.equal(player.get().status,'idle')
})
test('volume preference survives a fade and an app restart',()=>{
  const map = new Map()
  const old=Object.getOwnPropertyDescriptor(globalThis,'localStorage')
  Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{setItem:(k,v)=>map.set(k,v),getItem:k=>map.get(k)}})
  try {
    const {player,refs}=setup()
    player.setVolume(2)
    assert.equal(player.volume(),1)
    player.tune(2)
    player.setVolume(.35)
    player.sendVolume(0)
    assert.equal(refs[0].volume,0)
    player.pauseHere()
    const second=setup().player
    assert.equal(second.volume(),.35)
    assert.equal(second.get().index,2)
    assert.equal(second.playingHere(),false)
  } finally {
    if(old) Object.defineProperty(globalThis,'localStorage',old)
    else delete globalThis.localStorage
  }
})
test('starting another local player stops the radio and vice versa',()=>{
  const a=setup(), b=setup()
  const disconnect=oneAtATime([a.player,b.player])
  a.player.tune(1); a.refs[0].onplaying()
  b.player.tune(0); b.refs[0].onplaying()
  assert.equal(a.player.playingHere(),false)
  a.player.toggle(); a.refs[1].onplaying()
  assert.equal(b.player.playingHere(),false)
  a.player.pauseHere()
  disconnect()
})
test('Spotify local filter respects manual mute, disable, return to music, and stale metadata',()=>{
  const js=read('crates/host/src/spotify.js')
  new Function(read('crates/host/src/cab_sound.js')+'\n'+js)
  const from=js.indexOf('// AtlasPlay · opt-in')
  const to=js.indexOf('const item =',from)
  assert.ok(from>=0 && to>from)
  let now=100
  const song={muted:false}, silent={muted:true}
  const f=runInNewContext(js.slice(from,to)+'\n({sponsored, trackAd, silenceAds, enable(on){filterOn=on;silenceAds()}})',
    {known:new Set([song,silent]),here:()=>true,Date:{now:()=>now}})
  assert.equal(f.sponsored({isSponsored:true}),true)
  assert.equal(f.sponsored({__typename:'Album'}),false)
  const ad={track:{uri:'spotify:ad:sample'},duration:20000}
  f.trackAd(ad)
  assert.equal(song.muted,false)
  f.enable(true)
  assert.equal(song.muted,true)
  f.trackAd({track:{uri:'spotify:track:sample'}})
  assert.equal(song.muted,false)
  assert.equal(silent.muted,true)
  f.trackAd(ad)
  f.enable(false)
  assert.equal(song.muted,false)
  f.enable(true)
  now+=22000
  f.silenceAds()
  assert.equal(song.muted,false)
  assert.equal(silent.muted,true)
})
test('every bundled model selects its own local WebP by vehicle ID, with player photos first',()=>{
  assert.equal(new Set(models).size,48)
  for (const model of models) {
    const [brandId]=model.split('.')
    const truck = {brandId,id:'vehicle.'+model}
    const selected=matchedWallpaper(truck,[])
    assert.equal(selected.id,'atlas-'+model)
    assert.equal(selected.variants.light,'/wallpapers/trucks/'+model+'.webp')
    const data=readFileSync(new URL('../ui/public'+selected.variants.light,import.meta.url))
    assert.equal(data.subarray(8,12).toString(),'WEBP')
    const custom={id:'custom:my pic',name:model+'.jpg'}
    assert.equal(matchedWallpaper(truck,[{id:'custom:make',name:brandId},custom]),custom)
  }
  assert.equal(matchedWallpaper({brandId:'unknown',id:'mod.example'},[]),null)
})
test('radio uses the same station mirror, and stale callbacks cannot stop a new station',()=>{
  const {player,refs}=setup()
  player.tune(1)
  const late=refs[0].onerror
  late()
  assert.equal(refs[1].src,stations[1].backup[0])
  refs[1].onplaying()
  late()
  assert.equal(player.get().status,'playing')
  player.pauseHere()
  assert.equal(refs[1].paused,true)
})

test('Radio uses Windows, ignores late replies, falls back and releases both players', () => {
  assert.deepEqual(JSON.parse(read('crates/host/src/radio-presets.json')),stations.map(s => s.url))
  const messages = [], previous = globalThis.window
  globalThis.window = Object.assign(new EventTarget(),{chrome:{webview:{postMessage:m=>messages.push(m)}}})
  const reply = (number,playing)=>window.dispatchEvent(new CustomEvent('atlas-radio',{detail:{number,playing}}))
  const audio = {pause(){},removeAttribute(){},load(){},async play(){}}
  const player = createRadio(()=>audio)
  try {
    player.tune(1)
    assert.equal(messages[0].type,'radioTune')
    reply(1,true)
    assert.equal(player.get().status,'playing')
    player.setVolume(.4)
    assert.deepEqual(messages.at(-1),{type:'radioVolume',number:1,level:.4})
    player.tune(0)
    reply(1,false)
    assert.equal(player.output(),'Windows')
    reply(2,false)
    assert.deepEqual(messages.at(-1),{type:'radioStop',number:2})
    assert.equal(player.output(),'Web')
    assert.equal(audio.src,stations[0].url)
    audio.onplaying()
    assert.equal(player.get().status,'playing')
    player.toggle()
    assert(!player.playingHere())
    player.tune(2)
    player.toggle()
    reply(3,true)
    assert.equal(player.get().status,'idle')
  } finally {
    player.pauseHere()
    globalThis.window = previous
  }
})
