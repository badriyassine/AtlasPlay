import { useEffect, useState } from 'react'

function localMinute() {
  const now = new Date()
  return now.getHours() * 60 + now.getMinutes()
}

// Windows local time, including the system's current timezone and daylight saving rules.
export function useLocalTime() {
  const [minutes, setMinutes] = useState(localMinute)
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>
    const sync = () => {
      clearTimeout(timer)
      setMinutes(localMinute())
      timer = setTimeout(sync, 60010 - Date.now() % 60000)
    }
    sync()
    document.addEventListener('visibilitychange',sync)
    window.addEventListener('focus',sync)
    return () => {
      clearTimeout(timer)
      document.removeEventListener('visibilitychange',sync)
      window.removeEventListener('focus',sync)
    }
  },[])
  return minutes
}
