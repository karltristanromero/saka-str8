#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Env, Address
};

/// Storage key enum for contract state
#[contracttype]
pub enum DataKey {
    Order(u64),
}

/// Order struct representing a single transaction in Saka-STR8
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub buyer: Address,
    pub farmer: Address,
    pub amount: i128,
    pub delivered: bool,
}

/// Main contract struct
#[contract]
pub struct SakaStr8Contract;

#[contractimpl]
impl SakaStr8Contract {

    /// Creates an order and simulates locking funds into escrow
    /// WHY: This represents the buyer selecting a farmer's listing
    /// and committing payment into escrow before delivery.
    pub fn create_order(
        env: Env,
        order_id: u64,
        buyer: Address,
        farmer: Address,
        amount: i128,
    ) {
        // Require buyer authorization to ensure legitimacy
        buyer.require_auth();

        let key = DataKey::Order(order_id);

        // Prevent duplicate orders (edge case protection)
        if env.storage().persistent().has(&key) {
            panic!("Order already exists");
        }

        // Store order with "not delivered" state
        let order = Order {
            buyer: buyer.clone(),
            farmer,
            amount,
            delivered: false,
        };

        env.storage().persistent().set(&key, &order);
    }

    /// Confirms delivery and releases escrow logically
    /// WHY: This represents the buyer confirming that goods were delivered,
    /// which triggers the release of funds to the farmer.
    pub fn confirm_delivery(env: Env, order_id: u64, buyer: Address) {
        // Only buyer can confirm delivery
        buyer.require_auth();

        let key = DataKey::Order(order_id);

        let mut order: Order = env.storage()
            .instance()
            .get(&key)
            .expect("Order not found");

        // Prevent unauthorized confirmation
        if order.buyer != buyer {
            panic!("Unauthorized");
        }

        // Prevent double release of funds
        if order.delivered {
            panic!("Already delivered");
        }

        // Mark as delivered (escrow release condition met)
        order.delivered = true;

        env.storage().persistent().set(&key, &order);
    }

    /// Getter function for reading order state
    /// WHY: Needed for verification and frontend display
    pub fn get_order(env: Env, order_id: u64) -> Order {
        env.storage()
            .instance()
            .get(&DataKey::Order(order_id))
            .expect("Order not found")
    }
}

// Required to include external test module
#[cfg(test)]
mod test;