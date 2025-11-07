#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, String, symbol_short};

// Structure to store Real Estate Property details
#[contracttype]
#[derive(Clone)]
pub struct Property {
    pub property_id: u64,
    pub name: String,
    pub location: String,
    pub total_value: u64,      // Total property value in stroops
    pub total_tokens: u64,     // Total tokens representing the property
    pub available_tokens: u64, // Tokens available for purchase
    pub owner: Address,        // Original property owner
    pub is_active: bool,       // Property listing status
}

// Structure to track user token ownership
#[contracttype]
#[derive(Clone)]
pub struct TokenOwnership {
    pub user: Address,
    pub property_id: u64,
    pub tokens_owned: u64,
}

// Mapping property_id to Property struct
#[contracttype]
pub enum PropertyBook {
    Property(u64)
}

// Mapping (user, property_id) to TokenOwnership
#[contracttype]
pub enum OwnershipBook {
    Ownership(Address, u64)
}

// Counter for property IDs
const PROPERTY_COUNT: Symbol = symbol_short!("PROP_CNT");

#[contract]
pub struct RealEstateContract;

#[contractimpl]
impl RealEstateContract {
    
    // Function to tokenize a new real estate property
    pub fn tokenize_property(
        env: Env,
        owner: Address,
        name: String,
        location: String,
        total_value: u64,
        total_tokens: u64
    ) -> u64 {
        // Verify the owner is calling this function
        owner.require_auth();
        
        // Get and increment property counter
        let mut property_count: u64 = env.storage().instance().get(&PROPERTY_COUNT).unwrap_or(0);
        property_count += 1;
        
        // Create new property instance
        let property = Property {
            property_id: property_count,
            name,
            location,
            total_value,
            total_tokens,
            available_tokens: total_tokens,
            owner: owner.clone(),
            is_active: true,
        };
        
        // Store property data
        env.storage().instance().set(&PropertyBook::Property(property_count), &property);
        env.storage().instance().set(&PROPERTY_COUNT, &property_count);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Property tokenized with ID: {}", property_count);
        property_count
    }
    
    // Function to purchase fractional tokens of a property
    pub fn purchase_tokens(
        env: Env,
        buyer: Address,
        property_id: u64,
        token_amount: u64
    ) {
        // Verify the buyer is calling this function
        buyer.require_auth();
        
        // Get property details
        let mut property = Self::view_property(env.clone(), property_id);
        
        // Validate purchase
        if !property.is_active {
            log!(&env, "Property is not active");
            panic!("Property is not active for sale");
        }
        
        if token_amount > property.available_tokens {
            log!(&env, "Insufficient tokens available");
            panic!("Not enough tokens available");
        }
        
        if token_amount == 0 {
            log!(&env, "Token amount must be greater than 0");
            panic!("Invalid token amount");
        }
        
        // Update property available tokens
        property.available_tokens -= token_amount;
        env.storage().instance().set(&PropertyBook::Property(property_id), &property);
        
        // Update or create ownership record
        let ownership_key = OwnershipBook::Ownership(buyer.clone(), property_id);
        let mut ownership = env.storage().instance().get(&ownership_key).unwrap_or(TokenOwnership {
            user: buyer.clone(),
            property_id,
            tokens_owned: 0,
        });
        
        ownership.tokens_owned += token_amount;
        env.storage().instance().set(&ownership_key, &ownership);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Tokens purchased: {} for Property ID: {}", token_amount, property_id);
    }
    
    // Function to view property details
    pub fn view_property(env: Env, property_id: u64) -> Property {
        let key = PropertyBook::Property(property_id);
        
        env.storage().instance().get(&key).unwrap_or(Property {
            property_id: 0,
            name: String::from_str(&env, "Not_Found"),
            location: String::from_str(&env, "Not_Found"),
            total_value: 0,
            total_tokens: 0,
            available_tokens: 0,
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            is_active: false,
        })
    }
    
    // Function to view user's token ownership for a specific property
    pub fn view_ownership(env: Env, user: Address, property_id: u64) -> TokenOwnership {
        let key = OwnershipBook::Ownership(user.clone(), property_id);
        
        env.storage().instance().get(&key).unwrap_or(TokenOwnership {
            user: user.clone(),
            property_id,
            tokens_owned: 0,
        })
    }
}