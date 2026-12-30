// AtlasPlay · keep the user's tab, scroll position and playback when they return from Maps.
import { useLayoutEffect, useState } from 'react'
import { isInHost } from '../../shared/host'
import { SafariApp } from '../apps/safari/SafariApp'
import { load, newTab, selectTab, useSafari } from '../apps/safari/safari'
import { matchesSite, type Service, sites } from './services'

export function selectService(service: Service) {
  const state = useSafari.getState()
  const existing = state.tabs.find((t) => matchesSite(service, t.url))
  if (existing) {
    selectTab(existing.id)
    return
  }
  newTab()
  load(sites[service])
}

export function WebApp({ service }: { service: Service }) {
  const [ready, setReady] = useState(false)
  useLayoutEffect(() => {
    if (isInHost()) {
      selectService(service)
      setReady(true)
    }
  }, [service])
  if (!isInHost()) {
    return (
      <section className="app-panel not-built">
        <a href={sites[service]} target="_blank" rel="noreferrer" style={{ color: 'inherit', fontSize: 34 }}>
          {service === 'netflix' ? 'Netflix' : service === 'deezer' ? 'Deezer' : 'YouTube'} ↗
        </a>
      </section>
    )
  }
  return ready ? <SafariApp /> : null
}
