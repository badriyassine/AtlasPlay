import { type CSSProperties, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { postToHost } from '../../shared/host'
import type { PowerPhase } from '../state/power'
import { useLive } from '../state/store'
import { brandKey } from '../atlas/truck'
import { logoBrands } from './brand'
import './boot.css'

/**
 * Full-screen boot visuals for the power phases before `on` (see state/power.ts):
 * - `splash`: the truck's own boot screen, its brand logo on black.
 * - `connecting`: the AtlasPlay intro: the W mark appears, then "AtlasPlay" unrolls out of it to the right.
 * - `off`: black (the game hides the screen anyway while the electrics are off).
 */
export function BootScreen({ phase }: { phase: Exclude<PowerPhase, 'on'> }) {
  return (
    <div className={`boot boot-${phase}`} aria-hidden>
      {phase === 'splash' && <BrandSplash />}
      {phase === 'connecting' && <AtlasPlayIntro />}
    </div>
  )
}

interface LogoSource {
  src: string
  /** Shown in its own colours; otherwise drawn as a white silhouette, like most truck boot screens. */
  color: boolean
}

// These logos are stored locally, so the startup splash is also available offline.
const marks = new Map(Object.entries({
  "daf": "daf.color.svg",
  "freightliner": "freightliner.color.svg",
  "international": "international.svg",
  "iveco": "iveco.svg",
  "kenworth": "kenworth.color.png",
  "mack": "mack.svg",
  "man": "man.color.svg",
  "mercedes": "mercedes.svg",
  "peterbilt": "peterbilt.color.svg",
  "renault": "renault.color.png",
  "scania": "scania.color.svg",
  "setra": "setra.svg",
  "volvo": "volvo.svg",
  "westernstar": "westernstar.color.svg"
}))

function logoSources(brandId: string, brand: string, make: string): LogoSource[] {
  const ids = new Set([...logoBrands(brandId.toLowerCase(), brand),make])
  return [...ids].flatMap(id => {
    const file = marks.get(id)
    return file ? [{src: '/brand-logos/' + file, color:file.includes('.color.')}] : []
  })
}

function BrandSplash() {
  const truck = useLive((state) => state.truck)
  const [attempt, setAttempt] = useState(0)
  // For the host's startup log: the moment the logo is on the page.
  useEffect(() => {
    if (truck) postToHost({ type: 'startup', stage: 'truck logo shown' })
  }, [truck])
  if (!truck) return null

  const sources = logoSources(truck.brandId, truck.brand, brandKey(truck))
  return (
    <div className="boot-brand">
      {attempt < sources.length ? (
        <img
          key={sources[attempt].src}
          className={sources[attempt].color ? 'boot-brand-logo color' : 'boot-brand-logo'}
          src={sources[attempt].src}
          alt=""
          onError={() => setAttempt((current) => current + 1)}
        />
      ) : (
        <img className="boot-brand-logo color" src="/icons/atlas.svg" alt="" />
      )}
    </div>
  )
}

/**
 * The W mark scales in at the centre, then glides left while "AtlasPlay" is revealed out of it to the
 * right, ending as a centred pair. The mark's starting offset is half the width the text adds, measured
 * before the first paint (and again once the web font has loaded), so the mark starts exactly at the
 * centre whatever the font renders.
 */
function AtlasPlayIntro() {
  const wordmark = useRef<HTMLSpanElement>(null)
  const [shift, setShift] = useState(0)

  useLayoutEffect(() => {
    const element = wordmark.current
    if (!element) return
    const measure = () => {
      const gap = parseFloat(getComputedStyle(element.parentElement!).columnGap) || 0
      setShift((element.offsetWidth + gap) / 2)
    }
    measure()
    // Measure again once the web font is in: a fallback font has a different width.
    let active = true
    document.fonts.ready.then(() => active && measure())
    return () => {
      active = false
    }
  }, [])

  return (
    <div className="boot-intro" style={{ '--mark-shift': `${shift}px` } as CSSProperties}>
      <span className="boot-intro-mark">
        <img src="/icons/atlas.svg" alt="" />
      </span>
      <span ref={wordmark} className="boot-intro-wordmark">
        AtlasPlay
      </span>
    </div>
  )
}
