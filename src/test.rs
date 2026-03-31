#![cfg(test)]

use super::*;
use soroban_sdk::{Env, Address};
use soroban_sdk::testutils::Address as _; // REQUIRED for Address::generate

#[cfg(test)]
mod tests {
    use super::*;

    /// Test 1: Happy path (end-to-end MVP transaction)
    #[test]
    fn test_happy_path() {
        let env = Env::default();

        let buyer = Address::generate(&env);
        let farmer = Address::generate(&env);

        // Step 1: Buyer creates order (escrow lock)
        SakaStr8Contract::create_order(env.clone(), 1, buyer.clone(), farmer.clone(), 1000);

        // Step 2: Buyer confirms delivery (escrow release)
        SakaStr8Contract::confirm_delivery(env.clone(), 1, buyer.clone());

        // Verify final state
        let order = SakaStr8Contract::get_order(env.clone(), 1);
        assert!(order.delivered);
    }

    /// Test 2: Edge case (duplicate order)
    #[test]
    #[should_panic]
    fn test_duplicate_order() {
        let env = Env::default();

        let buyer = Address::generate(&env);
        let farmer = Address::generate(&env);

        SakaStr8Contract::create_order(env.clone(), 1, buyer.clone(), farmer.clone(), 1000);
        SakaStr8Contract::create_order(env.clone(), 1, buyer.clone(), farmer.clone(), 1000);
    }

    /// Test 3: State verification after MVP transaction
    #[test]
    fn test_state_verification() {
        let env = Env::default();

        let buyer = Address::generate(&env);
        let farmer = Address::generate(&env);

        SakaStr8Contract::create_order(env.clone(), 2, buyer.clone(), farmer.clone(), 500);
        SakaStr8Contract::confirm_delivery(env.clone(), 2, buyer.clone());

        let order = SakaStr8Contract::get_order(env.clone(), 2);

        assert_eq!(order.amount, 500);
        assert!(order.delivered);
    }

    /// Test 4: Unauthorized caller tries to confirm delivery
    #[test]
    #[should_panic]
    fn test_unauthorized_confirm() {
        let env = Env::default();

        let buyer = Address::generate(&env);
        let attacker = Address::generate(&env);
        let farmer = Address::generate(&env);

        SakaStr8Contract::create_order(env.clone(), 3, buyer.clone(), farmer.clone(), 1000);
        SakaStr8Contract::confirm_delivery(env.clone(), 3, attacker.clone());
    }

    /// Test 5: Double confirmation (double release attempt)
    #[test]
    #[should_panic]
    fn test_double_confirm() {
        let env = Env::default();

        let buyer = Address::generate(&env);
        let farmer = Address::generate(&env);

        SakaStr8Contract::create_order(env.clone(), 4, buyer.clone(), farmer.clone(), 1000);
        SakaStr8Contract::confirm_delivery(env.clone(), 4, buyer.clone());
        SakaStr8Contract::confirm_delivery(env.clone(), 4, buyer.clone());
    }
}