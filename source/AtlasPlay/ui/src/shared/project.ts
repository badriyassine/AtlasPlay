import { isInHost, postToHost } from './host'

/** Browser previews use the same two fixed destinations as the native host. */
const pages = {
  donate: 'https://github.com/sponsors/badriyassine',
  star: 'https://github.com/badriyassine/AtlasPlay',
} as const

export type ProjectLink = keyof typeof pages

export function previewProjectLink(site: ProjectLink) {
  window.open(pages[site], '_blank', 'noopener,noreferrer')
}

export function openCabProjectLink(site: ProjectLink) {
  if (isInHost()) postToHost({ type: 'projectLink', site })
  else previewProjectLink(site)
}
