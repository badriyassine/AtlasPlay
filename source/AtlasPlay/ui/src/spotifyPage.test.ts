import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import spotify from '../../crates/host/src/spotify.js?raw'

/**
 * Spotify's page script (crates/host/src/spotify.js) run against a stand-in for the page: what it says plays,
 * as Spotify Connect's state comes in on the page's dealer socket. Anything of the page not stood in for here
 * is a harmless nothing (calls, reads and `new` of it all give that nothing back).
 */

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Loose = any

const nothing: Loose = new Proxy(function () {}, {
  get: (_, key) =>
    key === 'then'
      ? undefined
      : key === Symbol.toPrimitive
        ? () => ''
        : key === Symbol.iterator
          ? () => [].values()
          : nothing,
  apply: () => nothing,
  construct: () => nothing,
})

class FakeSocket {
  listeners: Record<string, (event: { data: string }) => void> = {}
  readonly url: string
  constructor(url: string) {
    this.url = url
  }
  addEventListener(type: string, listener: (event: { data: string }) => void) {
    this.listeners[type] = listener
  }
}

/** The script run, and what it posted to the host. */
function runPage() {
  const posts: Loose[] = []
  let control: (event: Loose) => void = () => {}
  class HTMLMediaElement {
    paused = false
    ended = false
    muted = false
    addEventListener() {}
    play() {}
  }
  Object.assign(HTMLMediaElement.prototype, { play() {}, setMediaKeys() {} })
  class XMLHttpRequest {}
  Object.assign(XMLHttpRequest.prototype, { open() {}, setRequestHeader() {}, send() {} })
  const own: Record<PropertyKey, Loose> = {
    location: { hostname: 'open.spotify.com' },
    chrome: { webview: { postMessage: (message: Loose) => posts.push(message),
      addEventListener(type: string, listener: (event: Loose) => void) { if (type === 'message') control = listener } } },
    fetch: () => Promise.reject(new Error('offline')),
    WebSocket: FakeSocket,
    HTMLMediaElement,
    XMLHttpRequest,
    westplayCabSound: undefined,
    addEventListener() {},
    document: nothing,
    MutationObserver: nothing,
  }
  const page: Loose = new Proxy(own, {
    has: () => true,
    get: (_, key) =>
      key === Symbol.unscopables
        ? undefined
        : key === 'window' || key === 'top' || key === 'self'
          ? page
          : key in own
            ? own[key]
            : key in globalThis
              ? (globalThis as Loose)[key]
              : nothing,
    set: (_, key, value) => ((own[key] = value), true),
  })
  new Function('page', `with (page) {\n${spotify}\n}`)(page)
  const dealer = new page.WebSocket('wss://gew1-dealer.spotify.com/') as FakeSocket
  const hear = (cluster: Loose) =>
    dealer.listeners.message({ data: JSON.stringify({ uri: 'hm://connect-state/v1/cluster', payloads: [cluster] }) })
  const playback = () => posts.filter((post) => post?.playback).at(-1)?.playback
  const filter = (on: boolean) => control({ data: { action: 'adFilter', on } })
  return { hear, playback, filter, media: () => new HTMLMediaElement() }
}

const cluster = (device: Loose) => ({
  active_device_id: 'abc',
  devices: device ? { abc: { name: 'Web Player (AtlasPlay)', ...device } } : {},
  player_state: { track: { uri: 'spotify:track:1' }, is_playing: true, is_paused: false, duration: 200000 },
})

describe("Spotify's page script, its volume", () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  it('mutes a recognised ad only if enabled and restores audio at the next track', () => {
    const page = runPage()
    const audio = page.media()
    const silent = page.media()
    silent.muted = true
    audio.play()
    silent.play()
    const ad = cluster({ volume: 65535 })
    ad.player_state.track.uri = 'spotify:ad:example'
    page.hear(ad)
    expect(audio.muted).toBe(false)
    page.filter(true)
    expect(audio.muted).toBe(true)
    page.hear(cluster({ volume: 65535 }))
    expect(audio.muted).toBe(false)
    expect(silent.muted).toBe(true)
    page.hear(ad)
    page.filter(false)
    expect(audio.muted).toBe(false)
  })

  // The songs' names are asked for first (the session waited out here, the answer given without them).
  const heard = async (device: Loose) => {
    const page = runPage()
    page.hear(cluster(device))
    await vi.advanceTimersByTimeAsync(30000)
    return page.playback()
  }

  it("is the playing device's, 0 to 1", async () => {
    expect((await heard({ volume: 32768 }))?.volume).toBeCloseTo(0.5, 3)
  })

  it('is 0 when Connect leaves it out (0 is left out), not none', async () => {
    expect((await heard({ capabilities: { can_be_player: true } }))?.volume).toBe(0)
  })

  it("is none for a device whose volume can't be set, or with no device playing", async () => {
    expect((await heard({ volume: 65535, capabilities: { disable_volume: true } }))?.volume).toBeNull()
    expect((await heard(null))?.volume).toBeNull()
  })
})
