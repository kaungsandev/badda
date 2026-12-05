use std::sync::Arc;

use tauri::Manager;

use crate::core::result::AppResult;
use crate::core::traits::{AuthPort, InventoryPort};
use crate::features::auth;
use crate::features::bank::{self, BankHandle};
use crate::features::cafe::{self, CafeHandle};
use crate::features::inventory::{self, InventoryHandle};
use crate::features::market::{self, MarketHandle};
use crate::features::skills::{self, SkillsHandle};
use crate::features::wallet::{self, WalletHandle};
use crate::features::za::{self, ZaHandle};

/// Mounts every feature's state behind its port from `core::traits`.
///
/// Runs inside the setup hook because the application data directory is only
/// resolvable once the application handle exists. Commands never see this
/// function: they receive the port as `State<'_, Arc<dyn AuthPort>>`.
///
/// The wallet is mounted before the cafe because the cafe pays into it
/// (ADR 0015) and before the skills because learning spends from it (ADR 0022).
/// The inventory is mounted before the market because a purchase grants into it
/// (ADR 0018). Every feature opens the same SQLite file; `auth` runs first so
/// the `users` table exists when the others create their tables.
pub fn mount(app: &tauri::App) -> AppResult<()> {
    let auth: Arc<dyn AuthPort> = Arc::new(auth::state(app.handle())?);
    let wallet: WalletHandle = Arc::new(wallet::state(app.handle())?);
    let skills: SkillsHandle = Arc::new(skills::state(app.handle(), wallet.clone())?);
    let inventory: InventoryHandle = Arc::new(inventory::state(app.handle())?);
    let cafe: CafeHandle = Arc::new(cafe::state(wallet.clone()));

    let inventory_port: Arc<dyn InventoryPort> = inventory.clone();
    let market: MarketHandle = Arc::new(market::state(wallet.clone(), inventory_port));
    let za: ZaHandle = Arc::new(za::state(wallet.clone()));
    let bank: BankHandle = Arc::new(bank::state(app.handle(), wallet.clone(), auth.clone())?);

    app.manage(auth);
    app.manage(wallet);
    app.manage(skills);
    app.manage(inventory);
    app.manage(cafe);
    app.manage(market);
    app.manage(za);
    app.manage(bank);

    Ok(())
}
