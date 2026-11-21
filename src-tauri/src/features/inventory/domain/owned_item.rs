use crate::core::error::AppError;
use crate::core::ids::OwnedItemId;
use crate::core::result::AppResult;

/// One purchased copy of a product, owned by one account (ADR 0018).
///
/// The row stores the product id and the remaining cups only. Name, price,
/// total lifespan and effects are read from the market catalogue, so a
/// catalogue edit is visible immediately and no fact is stored twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedItem {
    id: OwnedItemId,
    user_id: String,
    product_id: String,
    remaining_cups: u64,
}

impl OwnedItem {
    /// A freshly granted copy: a new identity and its full lifespan.
    pub fn grant(user_id: &str, product_id: &str, lifespan_cups: u64) -> AppResult<Self> {
        if lifespan_cups == 0 {
            return Err(AppError::validation(
                "lifespanCups",
                "An item needs at least one cup of lifespan.",
            ));
        }

        if user_id.is_empty() {
            return Err(AppError::validation(
                "userId",
                "The account is required.",
            ));
        }

        if product_id.is_empty() {
            return Err(AppError::validation(
                "productId",
                "A product is required.",
            ));
        }

        Ok(Self {
            id: OwnedItemId::generate(),
            user_id: user_id.to_owned(),
            product_id: product_id.to_owned(),
            remaining_cups: lifespan_cups,
        })
    }

    /// Rebuilds an item read from storage.
    pub fn restore(
        id: OwnedItemId,
        user_id: String,
        product_id: String,
        remaining_cups: u64,
    ) -> Self {
        Self {
            id,
            user_id,
            product_id,
            remaining_cups,
        }
    }

    pub fn id(&self) -> &OwnedItemId {
        &self.id
    }

    pub fn user_id(&self) -> &str {
        &self.user_id
    }

    pub fn product_id(&self) -> &str {
        &self.product_id
    }

    pub fn remaining_cups(&self) -> u64 {
        self.remaining_cups
    }
}
