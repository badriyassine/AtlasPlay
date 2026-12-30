import { afterEach, expect, it, vi } from 'vitest'
import { openCabProjectLink } from './project'
import rustProject from '../../../crates/host/src/project.rs?raw'

afterEach(() => vi.unstubAllGlobals())

it('sends a named request from the cab without accepting an address from a webview', () => {
  const postMessage = vi.fn()
  const open = vi.fn()
  vi.stubGlobal('window', { chrome: { webview: { postMessage } }, open })
  openCabProjectLink('donate')
  openCabProjectLink('star')
  expect(postMessage.mock.calls).toEqual([
    [{ type: 'projectLink', site: 'donate' }],
    [{ type: 'projectLink', site: 'star' }],
  ])
  expect(open).not.toHaveBeenCalled()
})

it('opens the same public pages in browser previews and Windows', () => {
  const open = vi.fn()
  vi.stubGlobal('window', { open })
  openCabProjectLink('donate')
  openCabProjectLink('star')
  for (const [index, url] of [
    'https://github.com/sponsors/badriyassine',
    'https://github.com/badriyassine/AtlasPlay',
  ].entries()) {
    expect(open).toHaveBeenNthCalledWith(index + 1, url, '_blank', 'noopener,noreferrer')
    expect(rustProject).toContain('"' + url + '"')
  }
})
