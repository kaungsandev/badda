# Feature — `cafe` (Rust)

## Responsibility

Owns the cafe part-time job rules (ADR 0013, ADR 0014): the component
catalogue, the order generator, the in-memory shift and the commands that drive
it. The shift is not persisted; closing the application discards it.

The UI mirror of the contract lives in `src/features/cafe/api/types.ts`, wrapped
by `src/features/cafe/api/client.ts` and driven by the shift screen in
`src/features/cafe/components/`.

## Public surface

| Export | Kind | Consumer |
| --- | --- | --- |
| `commands::get_menu::get_menu` | Tauri command | `app::ipc` |
| `commands::start_shift::start_shift` | Tauri command | `app::ipc` |
| `commands::get_shift::get_shift` | Tauri command | `app::ipc` |
| `commands::accept_order::accept_order` | Tauri command | `app::ipc` |
| `commands::add_component::add_component` | Tauri command | `app::ipc` |
| `commands::abandon_shift::abandon_shift` | Tauri command | `app::ipc` |
| `dto::{MenuDto, MenuOptionDto, ShiftDto, ShiftStatusDto, TicketDto, ActiveTicketDto, ChosenComponentDto, ComponentDto, AcceptOrderRequestDto, AddComponentRequestDto, StartShiftRequestDto}` | wire types | `commands` |
| `CafeHandle` | mounted state type | `app::state` |
| `state()` | constructor | `app::state::mount` |
| `register(builder)` | builder hook | `features::register` |

`CafeState` implements `core::traits::CafePort` with `Menu = MenuDto` and
`Shift = ShiftDto`; commands receive `State<'_, CafeHandle>` and never import
`features::cafe::domain`, `service` or `infrastructure`.

## Catalogue

Prices are whole game units. The price of a cup is the sum of its seven priced
components (sugar is always 0):

```
price = base + size + temperature + milk + flavour + extra + sugar
```

| Component | Options (id — name — price) |
| --- | --- |
| Size | `medium` Medium 0; `large` Large 2,000; `extra_large` Extra Large 5,000 |
| Base | `brew` Brew Coffee 5,000; `black_coffee` Black Coffee 5,000; `espresso` Espresso 6,800; `americano` Americano 6,000; `cappuccino` Cappuccino 7,000; `latte` Café Latte 7,000; `mocha` Café Mocha 7,500; `flat_white` Flat White 10,800; `piccolo` Piccolo Latte 7,800; `cold_brew` Cold Brew 9,800; `signature_iced_coffee` Signature Iced Coffee 10,800 |
| Temperature | `hot` Hot 0; `iced` Iced 500 |
| Milk | `regular` Regular Milk 0; `oat` Oat Milk 20,000; `no_milk` No Milk 0 |
| Flavour | `none` — 0; `caramel` Caramel 3,800; `vanilla` Vanilla 3,800; `white_chocolate` White Chocolate 3,300; `mocha_caramel` Mocha Caramel 3,300; `irish_nut_creme` Irish Nut Crème 3,800; `chocolate_macadamia` Chocolate Macadamia Nut 3,800 |
| Extra | `none` — 0; `extra_shot` Extra Shot 1,000; `extra_foam` Extra Foam 500; `lemon` Lemon 5,000; `yuzu` Yuzu 5,000; `orange` Orange 2,000; `apple` Apple 2,000 |
| Sugar | `normal` Normal 0; `less` Less Sugar 0; `none` No Sugar 0 |

## Commands

| Id | Request | Response |
| --- | --- | --- |
| `cafe.get_menu` | none | `{ ok: true, data: MenuDto }` |
| `cafe.start_shift` | `{ request: { userId } }` | `{ ok: true, data: ShiftDto }` |
| `cafe.get_shift` | none | `{ ok: true, data: ShiftDto \| null }` |
| `cafe.accept_order` | `{ request: { orderId } }` | `{ ok: true, data: ShiftDto }` |
| `cafe.add_component` | `{ request: { component, optionId } }` | `{ ok: true, data: ShiftDto }` |
| `cafe.abandon_shift` | none | `{ ok: true, data: ShiftDto }` |

`MenuDto` is seven arrays of `{ id, name, price }`:
`sizes`, `bases`, `temperatures`, `milks`, `flavours`, `extras`, `sugars`.

`ShiftDto` is:

```
{
  status: "running" | "finished",
  remainingSeconds: number,
  served: number,
  target: number,
  payout: number,
  waiting: [{ id, label }],
  active: null | {
    id: number,
    label: string,
    nextStep: "size" | "base" | "temperature" | "milk" | "flavour" | "extra" | "sugar" | "serve",
    chosen: [{ component, optionId }]
  }
}
```

`component` accepts the same eight step names. `optionId` is ignored for the
closing `serve` step; the client sends an empty string.

`cafe.get_shift` reads the current shift, advances it to now and answers `null`
until the first `cafe.start_shift`. Every other cafe command that returns a
shift also advances it before acting.

Events: none. There is no background ticker; the UI polls `cafe.get_shift`
(ADR 0014).

## Error codes

| Code | Raised when |
| --- | --- |
| `cafe.shift_already_running` | `start_shift` while a shift is unfinished |
| `cafe.no_shift` | A command needs a shift and none was started (`get_shift` answers `null` instead) |
| `cafe.shift_finished` | `accept_order`, `add_component` or `abandon_shift` after the shift closed |
| `cafe.order_not_queued` | `accept_order` names an id that is not waiting |
| `cafe.order_in_progress` | `accept_order` while another cup is being built |
| `cafe.no_active_order` | `add_component` before a waiting ticket was accepted |
| `cafe.wrong_component` | The step is out of order, or the option does not match the ticket |

## Rules

| Rule | Where |
| --- | --- |
| Sugar, flavour and extra each carry a `none` option that is silent in the label | `domain/order.rs` |
| A milk-default base never generates `no_milk` | `domain/order.rs` |
| `cold_brew` and `signature_iced_coffee` are always iced | `domain/order.rs` |
| `lemon` and `yuzu` are generated only for `espresso`; `orange` and `apple` only for `cold_brew` | `domain/order.rs` |
| The label is `size`, `Iced` when iced, flavour, `Oat Milk` when oat, base, then `with <extra> and <sugar>`; a normal sugar level is silent | `domain/order.rs` |
| The price is the sum of the seven priced components | `domain/order.rs` |
| Every cup is built in the order size → base → temperature → milk → flavour → extra → sugar → serve | `domain/order.rs`, `domain/recipe.rs` |
| A wrong step or a wrong option is rejected and the step does not advance | `domain/shift.rs` |
| The first customer arrives at 0:00; later arrivals follow at 5–10 second intervals | `domain/shift.rs` |
| At most five tickets wait; the active cup is not counted; a further arrival is discarded without a penalty | `domain/shift.rs` |
| One cup is built at a time | `domain/shift.rs` |
| The shift closes at ten minutes and discards waiting and active orders | `domain/shift.rs`, `service/cafe_service.rs` |
| The shift target is 25 cups; serving adds the ticket price to the revenue and orders beyond the target still pay | `domain/shift.rs` |
| Payout is one percent of the revenue, floored, halved below twenty-five served or when the shift is left early | `domain/shift.rs` |
| Only one shift runs; a finished shift is replaced by the next `start_shift` | `service/cafe_service.rs` |
| The shift belongs to the `userId` passed to `start_shift` | `service/cafe_service.rs` |
| Closing the shift credits its payout once to that account's wallet through `WalletPort` | `service/cafe_service.rs` (ADR 0015) |
| A rejected credit stays queued and is retried on later cafe calls; it is never queued twice | `service/cafe_service.rs` |
| The domain receives elapsed `Duration`; only the service reads `Instant` | `service/cafe_service.rs` |

## Layers

| Layer | Files |
| --- | --- |
| `commands/` | `get_menu.rs`, `start_shift.rs`, `get_shift.rs`, `accept_order.rs`, `add_component.rs`, `abandon_shift.rs` — deserialise, one port call, return the DTO |
| `dto/` | `menu_dto.rs`, `shift_dto.rs` — wire types and domain → DTO mapping |
| `service/` | `cafe_service.rs` — one method per intent, shift lock, clock anchor |
| `domain/` | `menu.rs` (catalogue), `order.rs` (components, order, generator, label), `recipe.rs` (active cup), `shift.rs` (queue, served totals, payout), `ports.rs` (`RandomSource`); no `tauri`, no `Instant`, no `rand` |
| `infrastructure/` | `rand_source.rs` — `RandomSource` over `rand::rng()` |
| `mod.rs` | façade: `CafePort` implementation, `CafeHandle`, `state()`, `register()` |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| `Mutex<Runtime>` holding the session, its `Instant` and the pending payouts | `service/cafe_service.rs` | process |
| Cheap clone of the shift returned per command | `service/cafe_service.rs` | call |
| `Arc<dyn RandomSource>` | `service/cafe_service.rs` | process |
| `Arc<dyn WalletPort>` and the pending-payout queue | `service/cafe_service.rs` | process |

Mounted once in `app::state::mount` as `Arc<dyn CafePort<…>>`.

## Wallet integration

The shift pays into the owner's wallet (ADR 0015). `cafe.start_shift` carries the
`userId` the UI already holds; the service remembers it in the session. When the
shift closes — at ten minutes or through `cafe.abandon_shift` — the payout is
recorded once and credited through `core::traits::WalletPort`.

If the credit is rejected, the amount stays in the service's pending queue. Every
later cafe call retries it, and `cafe.start_shift` flushes the queue before it
replaces a finished session. The core emits no cafe event for this: the wallet
emits `wallet:balance_changed` after a successful credit. No shift record is
stored.

## Not implemented

- No persistence: no cafe table, no saved shift and no shift history.
- No events and no background task.
- No payment from the player: the cafe only credits the payout to the wallet.
- The ticket label is the order name only; no dialogue template is applied.
- No tests, fixtures or benchmarks.
