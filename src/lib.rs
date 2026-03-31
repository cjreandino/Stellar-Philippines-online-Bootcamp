#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, symbol_short};

// 1. Custom Data Structure (Shows advanced logic)
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentRecord {
    pub doc_type: String,   // e.g., "Barangay Clearance"
    pub issued_at: u64,     // Timestamp
    pub is_valid: bool,     // Status
}

#[contract]
pub struct SelyoContract;

#[contractimpl]
impl SelyoContract {
    // 2. Issuance Logic with Authorization
    pub fn issue_document(env: Env, admin: Address, resident: Address, doc_type: String) {
        // High-level security check: Only the Admin (Captain) can sign this
        admin.require_auth();

        let record = DocumentRecord {
            doc_type,
            issued_at: env.ledger().timestamp(),
            is_valid: true,
        };

        // 3. Persistent Storage (The 'Seal')
        // We use the resident's address as the unique key
        env.storage().persistent().set(&resident, &record);
    }

    // 4. Verification Logic
    pub fn verify_document(env: Env, resident: Address) -> Option<DocumentRecord> {
        env.storage().persistent().get(&resident)
    }

    // 5. Revocation Logic (Adding complexity)
    pub fn revoke_document(env: Env, admin: Address, resident: Address) {
        admin.require_auth();
        if let Some(mut record) = env.storage().persistent().get::<Address, DocumentRecord>(&resident) {
            record.is_valid = false;
            env.storage().persistent().set(&resident, &record);
        }
    }
}