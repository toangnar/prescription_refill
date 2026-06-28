# prescription_refill

## Project Title
prescription_refill

## Project Description
`prescription_refill` is a Soroban smart contract that records medical prescriptions on the Stellar blockchain and manages their refill lifecycle. A doctor authorizes a prescription with a fixed number of refills; pharmacies submit refill requests and the contract enforces the refill cap while preventing any single pharmacy from dispensing the same prescription twice in a row. All state is stored on-chain so the doctor, the patient, and any auditing party can independently verify what was issued and what was dispensed.

## Project Vision
Build a tamper-evident, low-cost prescription backbone for clinics and pharmacies that can plug into existing e-prescribing workflows. The long-term goal is to give patients portable proof of their prescriptions across providers, let regulators audit dispense events in real time, and cut fraud from double-dispensing and unauthorized refills by replacing paper slips with on-chain records that any authorized party can verify.

## Key Features
- Doctor-issued prescriptions stored on-chain with an explicit refill allowance (`issue_prescription`).
- Pharmacy refill requests recorded on-chain as a precondition to dispensing (`request_refill`).
- Refill counter enforcement and double-dispense prevention: a pharmacy must request again before each dispense, and is capped at the doctor's authorized refill count (`dispense_refill`).
- Public read-only view of remaining refills for any prescription (`remaining_refills`).
- `require_auth` on every state-changing call so only the doctor can issue and only the pharmacy can dispense against its own request.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** healthcare dApp — see `contracts/prescription_refill/src/lib.rs` for the full prescription_refill business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CDSKZSVGQKIV2YLLABKNX7CR4RFMX3GEAXOC67GRFCWGBDCJG2BXV5GC`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/e6f09e76e9db530dbf307c2bfda8484105facb888d6c576083a599111a5ca40d`

## Future Scope
- Add a `cancel_prescription` function callable only by the issuing doctor so terminated therapies immediately stop being dispensable.
- Emit Soroban contract events on issue, request, and dispense so off-chain indexers and patient-facing apps can subscribe to refill activity in real time.
- Introduce dosage metadata (amount, frequency, duration) and an expiry timestamp on the prescription so the contract can reject refills past the valid period.
- Integrate with a payment flow where the patient pre-authorizes a small USDC fee to the pharmacy on each successful dispense.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `prescription_refill` (healthcare)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
