import { useEffect, useState, useSyncExternalStore } from 'react'
import { formatGameTime } from '../../shared/format'
import { useLocalTime } from './localTime'
import type { MusicPlayer } from '../apps/musicWithGame'
import { useClockStyle } from '../state/hooks'
import { useCabin, useLive } from '../state/store'
import type { Route } from '../state/navigation'
import { useSafari } from '../apps/safari/safari'

export function idleClock(players: MusicPlayer[]) {
  const playing = () => players.some(player => player.playingHere())
  const watch = (fn: () => void) => {
    const stops = players.map(player => player.subscribe(fn))
    return () => stops.forEach(stop => stop())
  }
  return function IdleClock({route}: {route: Route}) {
    const enabled = useCabin(state => state.idleClock && !state.truckScreen)
    const focus = useCabin(state => state.screenFocus)
    const guiding = useLive(state => !!state.route)
    const typing = useSafari(state => state.typing !== null && state.view === 'page')
    const busy = useSyncExternalStore(watch, playing)
    const [idle, setIdle] = useState(false)
    const [wakeCount, reset] = useState(0)
    const allow = enabled && !busy && !(route.kind === 'dashboard' && guiding) &&
      !(route.kind === 'app' && (route.app === 'maps' || route.app === 'settings' ||
        (typing && ['safari','youtubeWeb','deezer','netflix'].includes(route.app))))
    useEffect(() => {
      setIdle(false)
      if (!allow) return
      let timer: ReturnType<typeof setTimeout>
      const restart = () => {
        clearTimeout(timer)
        setIdle(false)
        timer = setTimeout(() => { if (!playing()) setIdle(true) }, 30000)
      }
      const touch = (event: Event) => {
        // Let the wake button consume the entire click. Never activate what's underneath it.
        if (!(event.target instanceof Element && event.target.closest('.atlas-sleep'))) restart()
      }
      restart()
      const events = ['pointerdown','wheel','keydown','click']
      for (const name of events) document.addEventListener(name, touch, true)
      return () => {
        clearTimeout(timer)
        for (const name of events) document.removeEventListener(name, touch, true)
      }
    }, [allow, route, wakeCount, focus])
    return allow && idle ? <Clock wake={() => {setIdle(false); reset(n => n+1)}} /> : null
  }
}

function Clock({wake}: {wake: () => void}) {
  const time = useLocalTime()
  const style = useClockStyle(false)
  return <button className="atlas-sleep" type="button" aria-label="Wake display"
    onClick={(e) => { e.stopPropagation(); wake() }}>
    {formatGameTime(time, style)}
  </button>
}
