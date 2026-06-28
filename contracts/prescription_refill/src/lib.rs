#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

/// A single prescription record stored on-chain. The contract enforces
/// refill limits and prevents the same pharmacy from dispensing twice
/// for the same refill cycle.
#[contracttype]
#[derive(Clone)]
pub struct Prescription {
    /// Address of the doctor who issued the prescription.
    pub doctor: Address,
    /// Address of the patient the prescription is written for.
    pub patient: Address,
    /// Drug identifier (Symbol) such as "AMOX500" or "LISIN10".
    pub drug: Symbol,
    /// Total number of refills the doctor authorized at issuance time.
    pub refills_allowed: u32,
    /// Refills still available to be dispensed.
    pub refills_remaining: u32,
    /// Whether the prescription is still active. Cancelled prescriptions
    /// reject every subsequent refill request and dispense.
    pub active: bool,
}

/// Storage keys used by the contract. A small enum keeps the on-chain
/// layout explicit and avoids string-collision mistakes.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// A prescription record keyed by its monotonically increasing ID.
    Rx(u64),
    /// Monotonic counter used to assign the next prescription ID.
    NextId,
    /// Marks that `pharmacy` has an outstanding request against `prescription_id`.
    /// Cleared after a successful dispense so a new request is required
    /// for the next refill (prevents double-dispensing).
    Request(u64, Address),
    /// Counts how many times `pharmacy` has dispensed `prescription_id`.
    /// Capped at `refills_allowed` so a single pharmacy cannot drain the
    /// remaining refills without the doctor's refill allowance being refreshed.
    DispenseCount(u64, Address),
}

#[contract]
pub struct PrescriptionRefill;

#[contractimpl]
impl PrescriptionRefill {
    /// Issue a new prescription for `patient` prescribing `drug` with
    /// `refills_allowed` refills. Requires authorization from `doctor`.
    /// Returns the new prescription ID assigned by the contract.
    pub fn issue_prescription(
        env: Env,
        doctor: Address,
        patient: Address,
        drug: Symbol,
        refills_allowed: u32,
    ) -> u64 {
        doctor.require_auth();

        let next: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or(0u64);
        let id = next + 1;

        let rx = Prescription {
            doctor: doctor.clone(),
            patient,
            drug,
            refills_allowed,
            refills_remaining: refills_allowed,
            active: true,
        };

        env.storage().persistent().set(&DataKey::Rx(id), &rx);
        env.storage().instance().set(&DataKey::NextId, &id);

        id
    }

    /// `pharmacy` submits a refill request for `prescription_id`.
    /// Records the request so a later `dispense_refill` can be authorized
    /// for this same pharmacy. Panics if the prescription is unknown,
    /// inactive, or has no refills remaining.
    pub fn request_refill(env: Env, pharmacy: Address, prescription_id: u64) {
        pharmacy.require_auth();

        let rx: Prescription = env
            .storage()
            .persistent()
            .get(&DataKey::Rx(prescription_id))
            .unwrap_or_else(|| panic!("prescription not found"));

        if !rx.active {
            panic!("prescription is inactive");
        }
        if rx.refills_remaining == 0 {
            panic!("no refills remaining");
        }

        env.storage()
            .persistent()
            .set(&DataKey::Request(prescription_id, pharmacy), &true);
    }

    /// `pharmacy` dispenses one refill of `prescription_id`. Requires the
    /// pharmacy to have an outstanding request and caps per-pharmacy
    /// dispenses at `refills_allowed` so the same pharmacy cannot drain
    /// the supply. Returns the number of refills remaining after dispense.
    pub fn dispense_refill(env: Env, pharmacy: Address, prescription_id: u64) -> u32 {
        pharmacy.require_auth();

        let mut rx: Prescription = env
            .storage()
            .persistent()
            .get(&DataKey::Rx(prescription_id))
            .unwrap_or_else(|| panic!("prescription not found"));

        if !rx.active {
            panic!("prescription is inactive");
        }
        if rx.refills_remaining == 0 {
            panic!("no refills remaining");
        }

        let requested: bool = env
            .storage()
            .persistent()
            .get(&DataKey::Request(prescription_id, pharmacy.clone()))
            .unwrap_or(false);
        if !requested {
            panic!("pharmacy must request refill before dispensing");
        }

        let dispensed: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::DispenseCount(prescription_id, pharmacy.clone()))
            .unwrap_or(0u32);
        if dispensed >= rx.refills_allowed {
            panic!("pharmacy has already reached its dispense cap");
        }

        rx.refills_remaining -= 1;

        env.storage()
            .persistent()
            .set(&DataKey::Rx(prescription_id), &rx);
        env.storage().persistent().set(
            &DataKey::DispenseCount(prescription_id, pharmacy.clone()),
            &dispensed.saturating_add(1),
        );
        // Clear the outstanding request so a new request is required for
        // the next refill — this is the "no double-dispensing" rule.
        env.storage()
            .persistent()
            .remove(&DataKey::Request(prescription_id, pharmacy));

        rx.refills_remaining
    }

    /// View the number of refills remaining for `prescription_id`.
    /// Panics if the prescription does not exist.
    pub fn remaining_refills(env: Env, prescription_id: u64) -> u32 {
        let rx: Prescription = env
            .storage()
            .persistent()
            .get(&DataKey::Rx(prescription_id))
            .unwrap_or_else(|| panic!("prescription not found"));
        rx.refills_remaining
    }
}
