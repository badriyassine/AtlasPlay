// AtlasPlay · Live streams only. No audio is bundled, recorded or started on page load.
// Add direct HTTPS streams here before building. Keep each id unique.
export const stations: {id:string;name:string;area:string;url:string;backup:string[]}[] = [
  { id: 'mars', name: 'Radio Mars', area: 'Casablanca', url: 'https://radiomars.ice.infomaniak.ch/radiomars-128.mp3', backup: [] },
  { id: 'hit', name: 'Hit Radio', area: 'Rabat', url: 'https://hitradio-maroc.ice.infomaniak.ch/hitradio-maroc-128.mp3', backup: ['https://stream.zeno.fm/une3a02mb'] },
  { id: 'aswat', name: 'Aswat', area: 'Maroc', url: 'https://broadcast.ice.infomaniak.ch/aswat-high.mp3?.mp3', backup: ['https://broadcast.ice.infomaniak.ch/aswat-high.mp3'] },
  { id: 'plus', name: 'Radio Plus', area: 'Agadir', url: 'https://stream.zeno.fm/bqdbb6hd0neuv', backup: ['https://stream-158.zeno.fm/bqdbb6hd0neuv', 'https://hosting.studioradiomedia.fr:3040/stream', 'https://stream.radio.co/s8cc7a5da4/listen'] },
  { id: 'mfm', name: 'MFM Radio', area: 'Maroc', url: 'https://a5.asurahosting.com:7980/radio.mp3', backup: [] },
  { id: 'atlantic-radio', name: 'Atlantic Radio', area: 'Maroc', url: 'https://atlantic-sonic.nindohost.net:9300/stream', backup: [] },
  { id: 'cap-radio', name: 'Cap Radio', area: 'Maroc', url: 'https://listen.radioking.com/radio/710810/stream/776366', backup: ['https://listen.radioking.com/radio/710810/stream/776360'] },
  { id: 'hashtag-radio', name: 'Hashtag Radio', area: 'Maroc', url: 'https://listen.radioking.com/radio/592426/stream/653230', backup: [] },
  { id: 'marrakech-plus', name: 'Marrakech Plus', area: 'Marrakech', url: 'https://cast5.my-control-panel.com/proxy/marrakec/stream', backup: [] },
  { id: 'medi1-hits', name: 'Medi1 Hits', area: 'Maroc', url: 'https://cdn.live.easybroadcast.io/medi1radio/Hits', backup: [] },
  { id: 'medi1-tarab', name: 'Medi1 Tarab', area: 'Maroc', url: 'https://cdn.live.easybroadcast.io/medi1radio/Tarab', backup: [] },
  { id: 'medina-fm', name: 'Medina FM', area: 'Maroc', url: 'https://medinafm.ice.infomaniak.ch/medinafm-128.mp3', backup: ['https://medinafm.ice.infomaniak.ch/medinafm-64.mp3'] },
  { id: 'medina-amazigh', name: 'Medina Amazigh', area: 'Maroc', url: 'https://medinaamazigh.ice.infomaniak.ch/medinaamazigh-128.mp3', backup: [] },
  { id: 'medina-andalou', name: 'Medina Andalou', area: 'Maroc', url: 'https://medinaandalou.ice.infomaniak.ch/medinaandalou-128.mp3', backup: [] },
  { id: 'medina-nostalgie', name: 'Medina Nostalgie', area: 'Maroc', url: 'https://medinanachat.ice.infomaniak.ch/medinanachat-128.mp3', backup: [] },
  { id: 'medina-tarab', name: 'Medina Tarab', area: 'Maroc', url: 'https://medinatarab.ice.infomaniak.ch/medinatarab-128.mp3', backup: [] },
  { id: 'ness-radio', name: 'Ness Radio', area: 'Maroc', url: 'https://radio.nessradio.net:8212/nessradio-hd', backup: [] },
  { id: 'radio-azawan', name: 'Radio Azawan', area: 'Maroc', url: 'https://az-maroc.ice.infomaniak.ch/az-maroc-128.mp3', backup: [] },
  { id: 'radio-marrakech', name: 'Radio Marrakech', area: 'Marrakech', url: 'https://listen.radioking.com/radio/654328/stream/717928', backup: [] },
  { id: 'rim-radio', name: 'RIM Radio', area: 'Maroc', url: 'https://streaming.rimradio.ma/live', backup: [] },
  { id: 'yabiladi-azawan', name: 'Yabiladi Azawan', area: 'Maroc', url: 'https://radio.yabiladi.com:9002/;stream.mp3', backup: [] },
  { id: 'yabiladi-chaabi', name: 'Yabiladi Chaabi', area: 'Maroc', url: 'https://radio.yabiladi.com:8102/;stream.mp3', backup: [] },
  { id: 'yabiladi-radio', name: 'Yabiladi Radio', area: 'Maroc', url: 'https://radio.yabiladi.com:8002/;stream.mp3', backup: [] },
]

type RadioState = { index: number; status: 'idle' | 'loading' | 'playing' | 'error'; volume: number }
type Listener = (started: boolean) => void
const key = 'atlas.radio.v1'
function initial(): RadioState {
  const state: RadioState = { index: 0, status: 'idle', volume: 0.6 }
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? '{}')
    state.index = Math.max(0, stations.findIndex((s) => s.id === saved.station))
    if (Number.isFinite(saved.volume)) state.volume = Math.max(0, Math.min(1, saved.volume))
  } catch { /* A restricted profile still has the presets. */ }
  return state
}

export function createRadio(makeAudio: () => HTMLAudioElement = () => new Audio()) {
  let state = initial()
  let stream: HTMLAudioElement | null = null
  let timeout: ReturnType<typeof setTimeout> | undefined
  const bridge = typeof window === 'undefined' ? undefined : window.chrome?.webview
  let attemptId = 0
  let nativeToken: number | null = null
  let detach: (() => void) | undefined
  let level = state.volume
  const listeners = new Set<Listener>()
  function update(change: Partial<RadioState>) {
    const before = state
    state = { ...state, ...change }
    if (before.volume !== state.volume || before.index !== state.index) {
      try {
        localStorage.setItem(key, JSON.stringify({ station: stations[state.index].id, volume: state.volume }))
      } catch { /* Preference changes still apply to this drive. */ }
    }
    const started = before.status !== 'playing' && state.status === 'playing'
    for (const fn of listeners) fn(started)
  }
  function close() {
    clearTimeout(timeout)
    timeout = undefined
    if (nativeToken !== null) {
      const number = nativeToken
      nativeToken = null
      detach?.()
      detach = undefined
      try { bridge?.postMessage({ type: 'radioStop', number }) } catch { /* Host closed. */ }
    }
    const old = stream
    stream = null
    if (old) {
      old.onplaying = old.onwaiting = old.onstalled = old.onerror = old.onended = null
      old.pause()
      old.removeAttribute('src')
      old.load()
      old.remove?.()
    }
  }
  function stop() {
    close()
    update({ status: 'idle' })
  }
  function play(index = state.index, attempt = 0, windowsFirst = true) {
    if (!Number.isInteger(index) || !stations[index]) return
    close()
    if (windowsFirst && bridge) {
      const number = ++attemptId
      nativeToken = number
      update({ index, status: 'loading' })
      const fallback = () => {
        if (nativeToken === number) play(index, 0, false)
      }
      const receive = (event: Event) => {
        const reply = (event as CustomEvent<{number: number; playing: boolean}>).detail
        if (nativeToken !== number || reply?.number !== number) return
        if (!reply.playing) return fallback()
        clearTimeout(timeout)
        timeout = undefined
        update({ status: 'playing' })
      }
      window.addEventListener('atlas-radio', receive)
      detach = () => window.removeEventListener('atlas-radio', receive)
      timeout = setTimeout(fallback, 8500)
      try { bridge.postMessage({ type: 'radioTune', number, index, level }) } catch { fallback() }
      return
    }
    const audio = makeAudio()
    stream = audio
    audio.volume = level
    audio.muted = false
    audio.preload = 'auto'
    // Keep one attached audio element across app changes. A cross-origin stream
    // goes directly to the audio decoder, without WebAudio or a CORS requirement.
    if (typeof document !== 'undefined' && document.body && audio instanceof HTMLAudioElement) {
      audio.hidden = true
      document.body.append(audio)
    }
    const station = stations[index]
    const choices = [station.url, ...station.backup]
    // A bounded reconnect to the primary after exhausting any known mirrors.
    const source = choices[attempt] ?? choices[0]
    let connected = false
    const fail = () => {
      if (stream !== audio) return
      close()
      if (attempt < choices.length) {
        play(index, attempt + 1, false)
        return
      }
      update({ status: 'error' })
    }
    const waiting = () => {
      if (stream !== audio) return
      if (state.status !== 'loading' || state.index !== index) update({ index, status: 'loading' })
      // Repeated waiting/stalled events must not continually extend the deadline.
      if (timeout == null) timeout = setTimeout(fail, connected ? 12000 : 9000)
    }
    audio.onerror = audio.onended = fail
    audio.onwaiting = waiting
    audio.onstalled = () => { if (audio.readyState < 3) waiting() }
    audio.onplaying = () => {
      if (stream !== audio) return
      clearTimeout(timeout)
      timeout = undefined
      connected = true
      update({ status: 'playing' })
    }
    waiting()
    try {
      audio.src = source
      audio.load()
      void audio.play().catch(fail)
    } catch { fail() }
  }
  function sendVolume(value: number) {
    if (!Number.isFinite(value)) return
    level = Math.max(0, Math.min(1, value))
    if (stream) stream.volume = level
    if (nativeToken !== null) bridge?.postMessage({ type: 'radioVolume', number: nativeToken, level })
  }
  function skip(direction: 1 | -1) {
    play((state.index + direction + stations.length) % stations.length)
  }
  return {
    name: 'atlasRadio',
    get: () => state,
    subscribe(fn: Listener) { listeners.add(fn); return () => { listeners.delete(fn) } },
    playingHere: () => stream !== null || nativeToken !== null,
    output: () => nativeToken !== null ? 'Windows' : stream ? 'Web' : '',
    pauseHere: stop, resumeHere: () => play(),
    tune(index: number) { level = state.volume; play(index) },
    toggle() { if (stream || nativeToken !== null) stop(); else { level = state.volume; play() } },
    skip,
    volume: () => state.volume,
    sendVolume,
    setVolume(value: number) { sendVolume(value); update({ volume: level }) },
  }
}
export const radio = createRadio()
