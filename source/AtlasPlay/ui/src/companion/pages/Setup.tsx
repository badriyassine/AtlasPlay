import { Group, Panel, Row } from '../room/parts'
import { ownName } from '../languages'
import { GLOW, useScreenAt } from '../room/screen'
import { GAME_NAMES } from '../setup'
import type { PageProps } from './page'

// Game selection, validation and installation belong exclusively to the native AtlasPlay window.
export function Setup({ setup, cw, uninstall, tutorial, chooseLanguage, settings }: PageProps) {
  useScreenAt('home', GLOW.home, null)
  const w = cw.setup
  return (
    <Panel place="page" title={w.title} sub="AtlasPlay">
      {setup.games.map((game, i) => (
        <Group key={game.dir} title={GAME_NAMES[game.kind]} place={4 + i}>
          <Row title={w.folder} detail={game.dir} />
        </Group>
      ))}
      <Group place={4 + setup.games.length}>
        <Row
          title={w.language}
          value={settings.settings?.language ? ownName(settings.settings.language) : w.languageAutomatic}
          link
          onClick={chooseLanguage}
        />
        <Row title={w.tutorial} link onClick={tutorial} />
        <Row title={cw.uninstall.row} danger onClick={uninstall} />
      </Group>
    </Panel>
  )
}
