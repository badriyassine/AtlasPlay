import { useEffect, useState } from 'react'

/** Must match --motion-duration in shell.css: how long the outgoing wallpaper stays under the incoming one. */
const TRANSITION_MS = 650

interface Layer {
  src: string
  key: number
}

/**
 * The wallpaper behind everything. A change of image crossfades: the incoming layer fades in on top of
 * the outgoing one, which is removed once the fade is over. Only the active picture and its outgoing layer are decoded.
 */
export function Wallpaper({ src }: { src: string }) {
  const [layers, setLayers] = useState<Layer[]>([{ src, key: 0 }])


  // A new image starts a crossfade. Adjusting state while rendering (instead of in an effect) is React's
  // pattern for state that follows a prop: the new layer is there in the very first render with it.
  const top = layers[layers.length - 1]
  if (top.src !== src) {
    setLayers([top, { src, key: top.key + 1 }])
  }

  useEffect(() => {
    if (layers.length < 2) return
    const timer = setTimeout(() => setLayers((current) => current.slice(-1)), TRANSITION_MS)
    return () => clearTimeout(timer)
  }, [layers])

  return (
    <div className="wallpaper-stack">
      {layers.map((layer) => (
        <img key={layer.key} className="wallpaper" decoding="async" src={layer.src} alt="" />
      ))}
    </div>
  )
}

