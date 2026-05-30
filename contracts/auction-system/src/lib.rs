#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, contracterror,
    token::Client as TokenClient,
    Address, Env, String,
    symbol_short,
};

// ─────────────────────────────────────────────────────────────────────────────
// Data structures
// ─────────────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, PartialEq, Debug)]
pub enum AuctionStatus {
    Active,
    Finalized,
    Cancelled,
}

#[contracttype]
#[derive(Clone)]
pub struct Auction {
    pub seller:           Address,
    pub token:            Address,
    pub item_description: String,
    pub reserve_price:    i128,
    pub deadline:         u64,
    pub highest_bid:      i128,
    pub highest_bidder:   Option<Address>,
    pub status:           AuctionStatus,
}

#[contracttype]
pub enum DataKey {
    Auction,
    Admin,
}

// ─────────────────────────────────────────────────────────────────────────────
// Errors
// ─────────────────────────────────────────────────────────────────────────────

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum AuctionError {
    AlreadyInitialized  = 1,
    NotInitialized      = 2,
    AuctionNotActive    = 3,
    AuctionExpired      = 4,
    AuctionNotExpired   = 5,
    BidTooLow           = 6,
    BidsExist           = 7,
    Unauthorized        = 8,
    InvalidDeadline     = 9,
    InvalidReservePrice = 10,
}

// ─────────────────────────────────────────────────────────────────────────────
// Contract
// ─────────────────────────────────────────────────────────────────────────────

#[contract]
pub struct AuctionContract;

#[contractimpl]
impl AuctionContract {

    /// One-time setup — record admin.
    pub fn initialize(env: Env, admin: Address) -> Result<(), AuctionError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(AuctionError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().extend_ttl(100_000, 100_000);
        Ok(())
    }

    /// Create a new auction.
    pub fn create_auction(
        env: Env,
        seller: Address,
        token: Address,
        item_description: String,
        reserve_price: i128,
        deadline: u64,
    ) -> Result<(), AuctionError> {
        if env.storage().instance().has(&DataKey::Auction) {
            return Err(AuctionError::AlreadyInitialized);
        }
        seller.require_auth();

        let now = env.ledger().timestamp();
        if deadline <= now { return Err(AuctionError::InvalidDeadline); }
        if reserve_price <= 0 { return Err(AuctionError::InvalidReservePrice); }

        let auction = Auction {
            seller, token, item_description, reserve_price, deadline,
            highest_bid: 0,
            highest_bidder: None,
            status: AuctionStatus::Active,
        };

        env.storage().instance().set(&DataKey::Auction, &auction);
        env.storage().instance().extend_ttl(100_000, 100_000);
        env.events().publish((symbol_short!("created"),), (now,));
        Ok(())
    }

    /// Place a bid — auto-refunds previous highest bidder.
    pub fn place_bid(env: Env, bidder: Address, amount: i128) -> Result<(), AuctionError> {
        bidder.require_auth();

        let mut auction = Self::load_auction(&env)?;
        if auction.status != AuctionStatus::Active { return Err(AuctionError::AuctionNotActive); }

        let now = env.ledger().timestamp();
        if now >= auction.deadline { return Err(AuctionError::AuctionExpired); }

        let min_bid = if auction.highest_bid == 0 { auction.reserve_price } else { auction.highest_bid + 1 };
        if amount < min_bid { return Err(AuctionError::BidTooLow); }

        let token = TokenClient::new(&env, &auction.token);

        // Refund previous bidder
        if let Some(ref prev) = auction.highest_bidder.clone() {
            token.transfer(&env.current_contract_address(), prev, &auction.highest_bid);
        }

        // Collect new bid
        token.transfer_from(
            &bidder, &bidder,
            &env.current_contract_address(),
            &amount,
        );

        let prev_highest = auction.highest_bid;
        auction.highest_bid = amount;
        auction.highest_bidder = Some(bidder.clone());

        env.storage().instance().set(&DataKey::Auction, &auction);
        env.storage().instance().extend_ttl(100_000, 100_000);
        env.events().publish((symbol_short!("bid"),), (bidder, amount, prev_highest));
        Ok(())
    }

    /// Finalise after deadline — sends winning bid to seller.
    pub fn finalize_auction(env: Env) -> Result<(), AuctionError> {
        let mut auction = Self::load_auction(&env)?;
        if auction.status != AuctionStatus::Active { return Err(AuctionError::AuctionNotActive); }

        let now = env.ledger().timestamp();
        if now < auction.deadline { return Err(AuctionError::AuctionNotExpired); }

        if auction.highest_bidder.is_some() {
            let token = TokenClient::new(&env, &auction.token);
            token.transfer(
                &env.current_contract_address(),
                &auction.seller,
                &auction.highest_bid,
            );
        }

        auction.status = AuctionStatus::Finalized;
        env.storage().instance().set(&DataKey::Auction, &auction);
        env.events().publish(
            (symbol_short!("final"),),
            (auction.highest_bidder.clone(), auction.highest_bid),
        );
        Ok(())
    }

    /// Cancel — only if no bids exist, only by seller.
    pub fn cancel_auction(env: Env, caller: Address) -> Result<(), AuctionError> {
        caller.require_auth();
        let mut auction = Self::load_auction(&env)?;

        if auction.status != AuctionStatus::Active { return Err(AuctionError::AuctionNotActive); }
        if auction.highest_bidder.is_some() { return Err(AuctionError::BidsExist); }
        if caller != auction.seller { return Err(AuctionError::Unauthorized); }

        auction.status = AuctionStatus::Cancelled;
        env.storage().instance().set(&DataKey::Auction, &auction);
        env.events().publish((symbol_short!("cancel"),), (env.ledger().timestamp(),));
        Ok(())
    }

    // ── Queries ──────────────────────────────────────────────────────────────

    pub fn get_auction(env: Env) -> Result<Auction, AuctionError> {
        Self::load_auction(&env)
    }

    pub fn get_highest_bid(env: Env) -> Result<i128, AuctionError> {
        Ok(Self::load_auction(&env)?.highest_bid)
    }

    pub fn get_highest_bidder(env: Env) -> Result<Option<Address>, AuctionError> {
        Ok(Self::load_auction(&env)?.highest_bidder)
    }

    pub fn get_admin(env: Env) -> Result<Address, AuctionError> {
        env.storage().instance().get(&DataKey::Admin).ok_or(AuctionError::NotInitialized)
    }

    pub fn get_time_remaining(env: Env) -> Result<u64, AuctionError> {
        let auction = Self::load_auction(&env)?;
        let now = env.ledger().timestamp();
        if now >= auction.deadline { Ok(0) } else { Ok(auction.deadline - now) }
    }

    // ── Internal ─────────────────────────────────────────────────────────────

    fn load_auction(env: &Env) -> Result<Auction, AuctionError> {
        env.storage().instance().get(&DataKey::Auction).ok_or(AuctionError::NotInitialized)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Ledger},
        token::{Client as TokenClient, StellarAssetClient},
        Env,
    };

    fn setup(env: &Env) -> (Address, Address, Address, Address, Address) {
        env.mock_all_auths();
        let admin   = Address::generate(env);
        let seller  = Address::generate(env);
        let bidder1 = Address::generate(env);
        let bidder2 = Address::generate(env);
        let contract_id = env.register_contract(None, AuctionContract);
        (admin, seller, bidder1, bidder2, contract_id)
    }

    #[test]
    fn test_full_flow() {
        let env = Env::default();
        let (admin, seller, bidder1, bidder2, cid) = setup(&env);
        let client = AuctionContractClient::new(&env, &cid);

        let tok_addr = env.register_stellar_asset_contract_v2(admin.clone()).address();
        let sac = StellarAssetClient::new(&env, &tok_addr);
        sac.mint(&bidder1, &10_000);
        sac.mint(&bidder2, &10_000);
        let tok = TokenClient::new(&env, &tok_addr);

        client.initialize(&admin);
        env.ledger().with_mut(|l| l.timestamp = 1_000);

        client.create_auction(
            &seller, &tok_addr,
            &String::from_str(&env, "Stellar NFT #001"),
            &1_000, &5_000,
        );

        tok.approve(&bidder1, &cid, &5_000, &200);
        client.place_bid(&bidder1, &1_500);
        assert_eq!(client.get_highest_bid(), 1_500);

        tok.approve(&bidder2, &cid, &5_000, &200);
        client.place_bid(&bidder2, &3_000);
        assert_eq!(client.get_highest_bid(), 3_000);

        // bidder1 refunded
        assert_eq!(tok.balance(&bidder1), 10_000);

        env.ledger().with_mut(|l| l.timestamp = 6_000);
        let before = tok.balance(&seller);
        client.finalize_auction();
        assert_eq!(tok.balance(&seller) - before, 3_000);
    }

    #[test]
    #[should_panic(expected = "BidsExist")]
    fn test_cancel_with_bids_panics() {
        let env = Env::default();
        let (admin, seller, bidder1, _, cid) = setup(&env);
        let client = AuctionContractClient::new(&env, &cid);

        let tok_addr = env.register_stellar_asset_contract_v2(admin.clone()).address();
        let sac = StellarAssetClient::new(&env, &tok_addr);
        sac.mint(&bidder1, &10_000);
        let tok = TokenClient::new(&env, &tok_addr);

        client.initialize(&admin);
        env.ledger().with_mut(|l| l.timestamp = 1_000);
        client.create_auction(&seller, &tok_addr,
            &String::from_str(&env, "Item"), &100, &5_000);

        tok.approve(&bidder1, &cid, &5_000, &200);
        client.place_bid(&bidder1, &500);
        client.cancel_auction(&seller); // must panic
    }

    #[test]
    fn test_cancel_no_bids() {
        let env = Env::default();
        let (admin, seller, _, _, cid) = setup(&env);
        let client = AuctionContractClient::new(&env, &cid);
        let tok_addr = env.register_stellar_asset_contract_v2(admin.clone()).address();

        client.initialize(&admin);
        env.ledger().with_mut(|l| l.timestamp = 1_000);
        client.create_auction(&seller, &tok_addr,
            &String::from_str(&env, "Item"), &100, &5_000);

        client.cancel_auction(&seller);
        assert_eq!(client.get_auction().status, AuctionStatus::Cancelled);
    }
}
