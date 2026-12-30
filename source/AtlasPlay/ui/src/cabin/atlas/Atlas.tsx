// AtlasPlay · 2026-12-29
import { useLayoutEffect, useRef, useState } from 'react'
import { IS_DEMO } from '../../shared/host'
import { Home as AppGrid } from '../home/Home'
import { useAppIcon } from '../state/hooks'
import { go, useLive } from '../state/store'
import { useText } from '../state/text'
import { makeHome, mountRadio, quickApps } from './panels'
import './atlas.css'

export function AtlasHome() {
  const [grid, setGrid] = useState(false)
  const truck = useLive((state) => state.truck)
  const youtubeWeb = useAppIcon('youtubeWeb')
  const netflix = useAppIcon('netflix')
  const spotify = useAppIcon('spotify')
  const radioIcon = useAppIcon('radio')
  const maps = useAppIcon('maps')
  const safari = useAppIcon('safari')
  const deezer = useAppIcon('deezer')
  const { apps, locale } = useText()
  const home = useRef<HTMLElement>(null)
  const french = locale.startsWith('fr')
  useLayoutEffect(() => {
    if (!home.current || grid || IS_DEMO) return
    const icons = { youtubeWeb, spotify, radio: radioIcon, maps, deezer, safari, netflix, all: '/icons/atlas-grid.svg' }
    const tiles = quickApps.map((id) => ({
      id,
      name: id === 'all' ? (french ? 'Toutes' : 'All apps') : id === 'youtubeWeb' ? 'YouTube' : apps[id],
      icon: icons[id],
    }))
    makeHome(home.current, truck, tiles, (app) => {
      if (app === 'all') setGrid(true)
      else go({ type: 'openApp', app })
    })
  }, [truck, grid, apps, french, youtubeWeb, spotify, radioIcon, maps, deezer, safari, netflix])
  // The companion's tutorial targets specific grid icons.
  if (IS_DEMO) return <AppGrid />
  if (grid) return (
    <>
      <AppGrid />
      <button type="button" className="ap-back" onClick={() => setGrid(false)}>‹ AtlasPlay</button>
    </>
  )
  return <section ref={home} className="screen home ap-home" aria-label="AtlasPlay" />
}

export function RadioApp() {
  const ref = useRef<HTMLElement>(null)
  const { locale } = useText()
  useLayoutEffect(() => {
    if (ref.current) return mountRadio(ref.current, locale)
  }, [locale])
  return <section className="app-panel ap-radio" aria-label="Radio" ref={ref} />
}
