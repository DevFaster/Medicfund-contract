#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub reference: String,
    pub provider: Address,
    pub asset: Address,
    pub amount: i128,
    pub due_ledger: u32,
    pub paid: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub reference: String,
    pub payer: Address,
    pub provider: Address,
    pub asset: Address,
    pub amount: i128,
    pub recorded_ledger: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Providers,
    Request(String),
    Receipt(String),
}

#[contract]
pub struct MedicFundRegistry;

#[contractimpl]
impl MedicFundRegistry {
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Providers, &Vec::<Address>::new(&env));
    }

    pub fn authorize_provider(env: Env, provider: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).expect("not initialized");
        admin.require_auth();
        let mut providers: Vec<Address> = env.storage().instance().get(&DataKey::Providers).unwrap_or(Vec::new(&env));
        if !providers.contains(&provider) { providers.push_back(provider); }
        env.storage().instance().set(&DataKey::Providers, &providers);
    }

    /// Store public payment metadata only; never store a patient identity or medical details.
    pub fn create_request(env: Env, provider: Address, reference: String, asset: Address, amount: i128, due_ledger: u32) {
        provider.require_auth();
        if amount <= 0 || reference.len() == 0 { panic!("invalid request"); }
        let providers: Vec<Address> = env.storage().instance().get(&DataKey::Providers).unwrap_or(Vec::new(&env));
        if !providers.contains(&provider) { panic!("provider not authorized"); }
        let key = DataKey::Request(reference.clone());
        if env.storage().persistent().has(&key) { panic!("request already exists"); }
        let request = Request { reference, provider, asset, amount, due_ledger, paid: false };
        env.storage().persistent().set(&key, &request);
        env.storage().persistent().extend_ttl(&key, 100, 5_000_000);
    }

    /// Record a verifier attestation after the backend independently confirms a settled payment.
    /// The authorized admin signs the call; the contract itself does not custody funds.
    pub fn record_receipt(env: Env, admin: Address, reference: String, payer: Address) -> Receipt {
        let configured_admin: Address = env.storage().instance().get(&DataKey::Admin).expect("not initialized");
        if admin != configured_admin { panic!("unauthorized verifier"); }
        admin.require_auth();
        payer.require_auth();
        let key = DataKey::Request(reference.clone());
        let mut request: Request = env.storage().persistent().get(&key).expect("request not found");
        if request.paid { panic!("request already paid"); }
        if env.ledger().sequence() > request.due_ledger { panic!("request expired"); }
        request.paid = true;
        env.storage().persistent().set(&key, &request);
        let receipt = Receipt { reference: request.reference, payer, provider: request.provider, asset: request.asset, amount: request.amount, recorded_ledger: env.ledger().sequence() };
        env.storage().persistent().set(&DataKey::Receipt(reference), &receipt);
        receipt
    }

    pub fn get_request(env: Env, reference: String) -> Option<Request> {
        env.storage().persistent().get(&DataKey::Request(reference))
    }

    pub fn get_receipt(env: Env, reference: String) -> Option<Receipt> {
        env.storage().persistent().get(&DataKey::Receipt(reference))
    }
}

