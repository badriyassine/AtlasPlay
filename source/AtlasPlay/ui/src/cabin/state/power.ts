/**
 * The screen's power sequence, driven by the truck's electrics:
 *
 *   off ──electrics on──▶ splash ──SPLASH_MS──▶ connecting ──CONNECTING_MS──▶ on
 *    ▲                                                                       │
 *    └────────────────────────────── electrics off ◀─────────────────────────┘
 *
 * The manufacturer logo is shown on each startup, including tablets and mid-drive starts.
 *
 * The game itself hides the screen while the electrics are off, so `off` is mostly bookkeeping.
 * The pairing step ("Connect your phone?") will sit between `connecting` and `on` once there is input (M2).
 */
export type PowerPhase = 'off' | 'splash' | 'connecting' | 'on'

export interface PowerState {
  phase: PowerPhase
  /** When the current phase started (ms, from the caller's clock). */
  since: number
  /** Whether the electrics state has been observed yet. */
  observed: boolean
}

/** The electrics switched (`truckScreen`: on a screen of the truck's own, which shows its brand as it boots;
 * not given, it is), or a tick of the clock. */
export type PowerEvent =
  { type: 'electrics'; on: boolean; at: number; truckScreen?: boolean } | { type: 'tick'; at: number }

export const SPLASH_MS = 2400
export const CONNECTING_MS = 2600

export const INITIAL_POWER: PowerState = { phase: 'off', since: 0, observed: false }

export function power(state: PowerState, event: PowerEvent): PowerState {
  switch (event.type) {
    case 'electrics': {
      if (!event.on) {
        return state.phase === 'off' && state.observed ? state : { phase: 'off', since: event.at, observed: true }
      }
      if (state.phase !== 'off') return state.observed ? state : { ...state, observed: true }
      return { phase: 'splash', since: event.at, observed: true }
    }
    case 'tick': {
      // Against the moment the phase is due (nextPhaseAt), computed the same way, so a tick sent for that
      // moment always advances it.
      const due = nextPhaseAt(state)
      if (due === null || event.at < due) return state
      return { ...state, phase: state.phase === 'splash' ? 'connecting' : 'on', since: event.at }
    }
  }
}

/** When (on the caller's clock) the current phase advances by itself, or `null` if it doesn't. */
export function nextPhaseAt(state: PowerState): number | null {
  if (state.phase === 'splash') return state.since + SPLASH_MS
  if (state.phase === 'connecting') return state.since + CONNECTING_MS
  return null
}
