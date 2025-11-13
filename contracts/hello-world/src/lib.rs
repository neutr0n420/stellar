#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, String, Symbol, symbol_short};

// Structure to store rental agreement details
#[contracttype]
#[derive(Clone)]
pub struct RentalAgreement {
    pub rental_id: u64,
    pub equipment_name: String,
    pub renter: Address,          // Hospital renting the equipment
    pub owner: Address,            // Equipment owner
    pub token_amount: i128,        // Rental payment in tokens
    pub duration_days: u64,        // Rental duration
    pub start_time: u64,           // Rental start timestamp
    pub is_active: bool,           // Rental status
    pub is_completed: bool,        // Completion status
}

// Mapping rental_id to RentalAgreement
#[contracttype]
pub enum RentalBook {
    Rental(u64)
}

// Counter for generating unique rental IDs
const RENTAL_COUNT: Symbol = symbol_short!("R_COUNT");

#[contract]
pub struct MedicalRentalContract;

#[contractimpl]
impl MedicalRentalContract {

    // Function to create a new rental agreement
    pub fn create_rental(
        env: Env,
        equipment_name: String,
        renter: Address,
        owner: Address,
        token_amount: i128,
        duration_days: u64
    ) -> u64 {
        // Authenticate the renter
        renter.require_auth();

        // Get and increment rental counter
        let mut rental_count: u64 = env.storage().instance().get(&RENTAL_COUNT).unwrap_or(0);
        rental_count += 1;

        // Get current timestamp
        let start_time = env.ledger().timestamp();

        // Create new rental agreement
        let rental = RentalAgreement {
            rental_id: rental_count,
            equipment_name,
            renter: renter.clone(),
            owner: owner.clone(),
            token_amount,
            duration_days,
            start_time,
            is_active: true,
            is_completed: false,
        };

        // Store rental agreement
        env.storage().instance().set(&RentalBook::Rental(rental_count), &rental);
        env.storage().instance().set(&RENTAL_COUNT, &rental_count);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Rental Agreement Created with ID: {}", rental_count);

        rental_count
    }

    // Function to complete a rental and mark payment as processed
    pub fn complete_rental(env: Env, rental_id: u64) {
        // Get rental agreement
        let mut rental = Self::view_rental(env.clone(), rental_id);

        // Verify rental exists and is active
        if rental.rental_id == 0 {
            log!(&env, "Rental not found");
            panic!("Rental not found");
        }

        if !rental.is_active {
            log!(&env, "Rental is not active");
            panic!("Rental is not active");
        }

        // Authenticate the owner (equipment provider)
        rental.owner.require_auth();

        // Mark rental as completed
        rental.is_active = false;
        rental.is_completed = true;

        // Update storage
        env.storage().instance().set(&RentalBook::Rental(rental_id), &rental);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Rental ID: {} has been completed", rental_id);
    }

    // Function to view rental agreement details
    pub fn view_rental(env: Env, rental_id: u64) -> RentalAgreement {
        let key = RentalBook::Rental(rental_id);
        
        env.storage().instance().get(&key).unwrap_or(RentalAgreement {
            rental_id: 0,
            equipment_name: String::from_str(&env, "Not_Found"),
            renter: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            token_amount: 0,
            duration_days: 0,
            start_time: 0,
            is_active: false,
            is_completed: false,
        })
    }

    // Function to check if rental is expired based on duration
    pub fn is_rental_expired(env: Env, rental_id: u64) -> bool {
        let rental = Self::view_rental(env.clone(), rental_id);
        
        if rental.rental_id == 0 {
            return true;
        }

        let current_time = env.ledger().timestamp();
        let rental_end_time = rental.start_time + (rental.duration_days * 86400); // Convert days to seconds
        
        current_time > rental_end_time
    }
}