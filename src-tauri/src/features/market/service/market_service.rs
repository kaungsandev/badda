use std::sync::{Arc, Mutex, MutexGuard};

use crate::core::error::AppError;
use crate::core::ids::OwnedItemId;
use crate::core::result::AppResult;
use crate::core::traits::{InventoryPort, WalletPort};

use crate::features::market::data::catalogue;
use crate::features::market::domain::Product;

/// One completed purchase: what the account paid from and what it received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Purchase {
    pub balance: u64,
    pub item_id: OwnedItemId,
}

/// A debit whose item could not be stored and whose refund did not go through
/// yet (ADR 0016 rule 8).
#[derive(Debug, Clone, PartialEq, Eq)]
struct PendingRefund {
    user_id: String,
    amount: u64,
}

/// Use cases of the market: list the catalogue and buy one product (ADR 0018).
///
/// The service owns no storage. Money moves through `WalletPort` (ADR 0016)
/// and the bought copy is granted through `InventoryPort` (ADR 0018).
pub struct MarketService {
    wallet: Arc<dyn WalletPort>,
    inventory: Arc<dyn InventoryPort>,
    pending_refunds: Mutex<Vec<PendingRefund>>,
}

impl MarketService {
    pub fn new(wallet: Arc<dyn WalletPort>, inventory: Arc<dyn InventoryPort>) -> Self {
        Self {
            wallet,
            inventory,
            pending_refunds: Mutex::new(Vec::new()),
        }
    }

    /// The static catalogue, in declaration order.
    pub fn products(&self) -> &'static [Product] {
        self.retry_pending_refunds();
        catalogue::products()
    }

    /// Buys one product for the account.
    ///
    /// The order is fixed (ADR 0016 rule 7): debit, then grant. A failed grant
    /// is refunded with the same amount; a failed refund stays queued and is
    /// retried before the next valid purchase.
    pub fn purchase(&self, user_id: &str, product_id: &str) -> AppResult<Purchase> {
        let product = catalogue::find(product_id).ok_or(AppError::MarketUnknownProduct)?;

        self.retry_pending_refunds();

        let balance = self.wallet.spend(user_id, product.price)?;

        match self.inventory.grant(user_id, product.id, product.lifespan_cups) {
            Ok(item_id) => Ok(Purchase { balance, item_id }),
            Err(error) => {
                self.refund(user_id, product.price);
                Err(error)
            }
        }
    }

    /// Gives the debit back after a failed grant. A failure is queued, never
    /// dropped.
    fn refund(&self, user_id: &str, amount: u64) {
        if let Err(error) = self.wallet.credit(user_id, amount) {
            tracing::error!(%error, %amount, "market refund could not be credited");

            self.enqueue_refund(PendingRefund {
                user_id: user_id.to_owned(),
                amount,
            });
        }
    }

    /// Retries every queued refund. One that still fails stays queued.
    fn retry_pending_refunds(&self) {
        let queued = {
            let mut pending = self.pending_refunds();
            std::mem::take(&mut *pending)
        };

        for refund in queued {
            if let Err(error) = self.wallet.credit(&refund.user_id, refund.amount) {
                tracing::error!(
                    %error,
                    amount = refund.amount,
                    "queued market refund could not be credited"
                );

                self.enqueue_refund(refund);
            }
        }
    }

    fn enqueue_refund(&self, refund: PendingRefund) {
        self.pending_refunds().push(refund);
    }

    fn pending_refunds(&self) -> MutexGuard<'_, Vec<PendingRefund>> {
        match self.pending_refunds.lock() {
            Ok(pending) => pending,
            Err(error) => {
                tracing::error!(%error, "market refund queue lock is poisoned");
                error.into_inner()
            }
        }
    }
}
