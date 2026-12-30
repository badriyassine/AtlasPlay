// AtlasPlay · web apps use real top-level pages in AtlasPlay's WebView2 browser.
export const sites = {
  youtubeWeb: 'https://www.youtube.com/',
  netflix: 'https://www.netflix.com/',
  deezer: 'https://www.deezer.com/',
}
export type Service = keyof typeof sites

export function matchesSite(service: Service, url: string) {
  try {
    const { protocol, hostname, port, username, password } = new URL(url)
    if (port || username || password) return false
    const domain = new URL(sites[service]).hostname.replace(/^www\./, '')
    return protocol === 'https:' && (hostname === domain || hostname === 'www.' + domain)
  } catch {
    return false
  }
}
