import { openProjectLink } from '../useHostStatus'
import { Button, Note, Panel } from '../room/parts'
import { GLOW, useScreenAt } from '../room/screen'
import type { PageProps } from './page'

export function Support({ cw }: PageProps) {
  const w = cw.support
  useScreenAt('home', GLOW.home, null)

  return (
    <Panel
      place="page"
      title={w.title}
      sub={w.sub}
      action={
        <>
          <Button glass onClick={() => void openProjectLink('donate')}>
            {w.button}
          </Button>
          <Button glass onClick={() => void openProjectLink('star')}>
            Star on GitHub
          </Button>
        </>
      }
    >
      <Note tone="calm">{w.note}</Note>
    </Panel>
  )
}
