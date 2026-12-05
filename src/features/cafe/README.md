# Feature — `cafe` (UI)

## Responsibility

The cafe part-time job screen: the catalogue, the waiting tickets, the
eight-step build, the shift clock and the result. The shift itself lives in the
Rust core (`src-tauri/src/features/cafe/`); this folder reads it by polling and
sends the player's actions.

The screen replaces the Home content while it is open. Leaving it never ends
the shift: the core keeps the clock running and reopening shows the same shift.

The shift belongs to the signed-in account. When it closes, the core credits
that account's wallet (ADR 0015) and shows one short Ding notification with the
cups served and the amount earned. The card below it carries the same summary.

The screen header carries the Cafe background music player. The audio file is
Cafe-only and lives at `public/cafe/audio/cafe-bgm.mp3`.

## Public surface

`index.ts` exports exactly:

| Export | Kind | Consumer |
| --- | --- | --- |
| `CafeScreen` | React component | `src/features/home/components/HomeScreen.tsx` |

`CafeScreen` takes `userId` — the signed-in account that owns the shift and
receives its payout — and `onExit`, which returns to Home. It does not navigate
and does not import the route registry.

## Commands and events

The commands live in the Rust core (see
`src-tauri/src/features/cafe/README.md`) and are wrapped in `api/client.ts`.

| Kind | Id | Payload | Result |
| --- | --- | --- | --- |
| command | `cafe.get_menu` | none | `{ ok: true, data: MenuDto }` |
| command | `cafe.start_shift` | `{ request: { userId } }` | `{ ok: true, data: ShiftDto }` |
| command | `cafe.get_shift` | none | `{ ok: true, data: ShiftDto \| null }` |
| command | `cafe.accept_order` | `{ request: { orderId } }` | `{ ok: true, data: ShiftDto }` |
| command | `cafe.add_component` | `{ request: { component, optionId } }` | `{ ok: true, data: ShiftDto }` |
| command | `cafe.abandon_shift` | none | `{ ok: true, data: ShiftDto }` |
| event | — | none | — |

No event subscription exists in this feature: the shift is read by polling
`cafe.get_shift` (ADR 0014). The `wallet:balance_changed` event belongs to the
`wallet` feature; this screen does not listen to it.

## Gateway

`api/types.ts` mirrors the Rust DTOs field-for-field (ADR 0003). `api/client.ts`
is the only module of this feature that calls `invoke`, through `src/lib/ipc`,
and the only module that maps between the wire shape and `model/`.

| Wrapper | Command | Returns |
| --- | --- | --- |
| `getMenu()` | `cafe.get_menu` | `Menu` |
| `startShift(userId)` | `cafe.start_shift` | `Shift` |
| `getShift()` | `cafe.get_shift` | `Shift \| null` |
| `acceptOrder(orderId)` | `cafe.accept_order` | `Shift` |
| `addComponent(step, optionId = '')` | `cafe.add_component` | `Shift` |
| `abandonShift()` | `cafe.abandon_shift` | `Shift` |

`addComponent` ignores `optionId` on the closing `serve` step; the empty string
is sent there. Failures are thrown as `IpcError` (`src/lib/ipc`); its `code` is
the stable error id below and the UI branches on it.

`isWrongComponent(error)` answers whether a rejection is `cafe.wrong_component`.
The gateway owns that check because it is the only module that knows the
transport error type; the screen uses it to pick the short three-second toast
instead of the full failure message.

## Model

`model/types.ts` holds the screen-facing types and imports no transport code:

| Type | Meaning |
| --- | --- |
| `BuildStep` | The eight ordered steps: `size`, `base`, `temperature`, `milk`, `flavour`, `extra`, `sugar`, `serve` |
| `MenuOption`, `Menu` | The catalogue, one list per step |
| `Ticket` | One waiting customer: id and spoken label |
| `ChosenComponent` | A placed component: step and option id |
| `ActiveTicket` | The cup being built: id, label, next step, placed components |
| `Shift` | Snapshot: status, remaining seconds, served, target, payout, waiting, active |
| `ShiftStatus` | `running` or `finished` |

`model/failure.ts` turns a rejection into the message sent through Ding.

## Screen behaviour

| Situation | What is rendered |
| --- | --- |
| Opening the screen | A shift is started automatically when none is running or the previous one has closed |
| Running | Time left, payout, served/target, waiting list, active cup |
| Finished on screen | Payout, served/target, "Start another shift", "Back to Home" |
| Start fallback | Start card with "Start shift", "Back to Home"; Ding reports a failed automatic start |
| Load failure | Ding error notification; "Try again" and "Back to Home" actions |

- The screen polls `cafe.get_shift` once per second while a running shift is
  open, so the countdown runs from 10:00 to 00:00 and new tickets appear.
- Accepting a ticket is disabled while another cup is in the build area.
- The build area offers every catalogue option of the current step. A wrong
  click is rejected by the core with `cafe.wrong_component`; the step does not
  advance and one short Ding toast — "Wrong option" — closes itself after three
  seconds. Ding holds `error` toasts until dismissed unless a `duration` is
  given, so that notification passes `duration: 3000` explicitly.
- Each build option uses an image-led card with a 48px SVG from
  `public/cafe/icons/<category>/<option-id>.svg` (ADR 0020). Step indicators
  and other Cafe controls continue to use Lucide. Base options use four
  columns; flavour and extra options use four columns at the wider breakpoint.
- Cafe load and command failures use Ding notifications instead of inline
  error messages.
- "End shift early" calls `cafe.abandon_shift` and shows the halved payout.
  "Back to Home" only closes the screen.
- The header plays `/cafe/audio/cafe-bgm.mp3` on open and loops it while the
  Cafe screen is mounted. The full music control — pulsing icon, status,
  volume slider and play/stop button — is always visible in a right-aligned
  column above the Home and End shift early buttons. Volume starts at 1 and
  applies to the audio element immediately. Stopping rewinds the track.
  Leaving the Cafe pauses it. A refused autoplay leaves the control stopped
  and usable.
- The payout is credited to the shift owner's wallet by the core when the shift
  closes, whether it ran out or was ended early. The screen shows the amount; it
  never writes the balance.
- The running → finished transition shows one Ding success notification:
  "Shift finished" with `N cups served — X earned`.

## Error codes

| Code | Meaning |
| --- | --- |
| `cafe.shift_already_running` | A shift is already running |
| `cafe.no_shift` | No shift has been started |
| `cafe.shift_finished` | The shift has already closed |
| `cafe.order_not_queued` | The ticket is no longer waiting |
| `cafe.order_in_progress` | Another cup is being built |
| `cafe.no_active_order` | No ticket has been accepted |
| `cafe.wrong_component` | The step or option does not match the ticket |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| Catalogue, shift snapshot, busy flag, last observed status | `hooks/useCafeShift.ts` | while the screen is open |
| Music playback state, volume and audio element | `hooks/useCafeBackgroundMusic.ts` | while the Cafe screen is mounted |
| Open/closed cafe screen | `home` feature | while Home is mounted |

The core is authoritative for the shift: the UI holds a projection that is
refetched on every poll and every command.

## Layers

| Layer | Files |
| --- | --- |
| `api/` | `types.ts` (DTO mirror), `client.ts` (wrappers + mappers) |
| `model/` | `types.ts`, `failure.ts` |
| `lib/` | `steps.ts` (step names, catalogue lookup), `format.ts` (clock, amounts), `notifications.ts` (shift summary, short wrong-option toast) |
| `hooks/` | `useCafeShift.ts`, `useCafeBackgroundMusic.ts` |
| `components/` | `CafeScreen.tsx`, `CafeBackgroundMusic.tsx`, `TicketQueue.tsx`, `ActiveCup.tsx`, `CupPreview.tsx`, `ShiftResult.tsx` |
| `index.ts` | exports `CafeScreen` |

## Not implemented

- No shift history and no saved shift: the core keeps the running shift in
  memory.
- Ding notifications report Cafe failures and the shift summary.
- No tests.
