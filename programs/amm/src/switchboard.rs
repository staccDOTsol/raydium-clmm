//! Minimal vendored subset of `switchboard-solana` 0.29.73's attestation
//! `FunctionAccountData` layout and signature validation. Keeping this local
//! avoids pulling the old `switchboard-solana` dependency tree (anchor 0.29 /
//! solana 1.x) into this anchor 1.0 / solana 3 program.
use anchor_lang::prelude::*;

pub const SWITCHBOARD_ATTESTATION_PROGRAM_ID: Pubkey =
    pubkey!("sbattyXrzedoNATfc4L31wC9Mhxsi1BmFhTiN8gDshx");

pub const FUNCTION_ACCOUNT_DISCRIMINATOR: [u8; 8] = [76, 139, 47, 44, 240, 182, 148, 200];

#[repr(u8)]
#[derive(Copy, Clone, Default, Debug, Eq, PartialEq)]
pub enum FunctionStatus {
    #[default]
    None = 0,
    Active = 1 << 0,
    NonExecutable = 1 << 1,
    Expired = 1 << 2,
    OutOfFunds = 1 << 3,
    InvalidPermissions = 1 << 4,
}

#[repr(u8)]
#[derive(Copy, Clone, Default, Debug, Eq, PartialEq)]
pub enum BoolWithLock {
    #[default]
    Disabled = 0,
    Enabled = 1,
    DisabledLocked = 2,
    EnabledLocked = 3,
}

#[repr(u8)]
#[derive(Copy, Clone, Default, Debug, Eq, PartialEq)]
pub enum VerificationStatus {
    #[default]
    None = 0,
    VerificationPending = 1 << 0,
    VerificationFailure = 1 << 1,
    VerificationSuccess = 1 << 2,
    VerificationOverride = 1 << 3,
}

impl From<u8> for VerificationStatus {
    fn from(value: u8) -> Self {
        match value {
            1 => VerificationStatus::VerificationPending,
            2 => VerificationStatus::VerificationFailure,
            4 => VerificationStatus::VerificationSuccess,
            8 => VerificationStatus::VerificationOverride,
            _ => VerificationStatus::default(),
        }
    }
}

#[zero_copy(unsafe)]
#[repr(packed)]
#[derive(Debug, PartialEq)]
pub struct Quote {
    pub enclave_signer: Pubkey,
    pub mr_enclave: [u8; 32],
    pub verification_status: u8,
    pub verification_timestamp: i64,
    pub valid_until: i64,
    pub quote_registry: [u8; 32],
    pub registry_key: [u8; 64],
    pub _ebuf: [u8; 256],
}

impl Default for Quote {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl Quote {
    pub fn is_verified(&self, clock: &Clock) -> bool {
        match self.verification_status.into() {
            VerificationStatus::VerificationOverride => true,
            VerificationStatus::VerificationSuccess => self.valid_until > clock.unix_timestamp,
            _ => false,
        }
    }
}

unsafe impl bytemuck::Pod for Quote {}
unsafe impl bytemuck::Zeroable for Quote {}

#[zero_copy(unsafe)]
#[repr(packed)]
#[derive(Debug, PartialEq)]
pub struct FunctionAccountData {
    pub is_scheduled: u8,
    pub is_triggered: u8,
    pub permissions: u32,
    pub status: FunctionStatus,
    pub bump: u8,
    pub creator_seed: [u8; 32],
    pub name: [u8; 64],
    pub metadata: [u8; 256],
    pub created_at_slot: u64,
    pub created_at: i64,
    pub updated_at: i64,
    pub enclave: Quote,
    pub mr_enclaves: [[u8; 32]; 32],
    pub container_registry: [u8; 64],
    pub container: [u8; 64],
    pub version: [u8; 32],
    pub params_schema: [u8; 256],
    pub default_container_params: [u8; 256],
    pub authority: Pubkey,
    pub attestation_queue: Pubkey,
    pub queue_idx: u32,
    pub address_lookup_table: Pubkey,
    pub schedule: [u8; 64],
    pub last_execution_timestamp: i64,
    pub next_allowed_timestamp: i64,
    pub trigger_count: u64,
    pub triggered_since: i64,
    pub permission_expiration: i64,
    pub num_requests: u64,
    pub requests_disabled: u8,
    pub requests_require_authorization: u8,
    pub reserved1: [u8; 8],
    pub requests_fee: u64,
    pub escrow_wallet: Pubkey,
    pub escrow_token_wallet: Pubkey,
    pub reward_escrow_wallet: Pubkey,
    pub reward_escrow_token_wallet: Pubkey,
    pub error_status: u8,
    pub num_routines: u64,
    pub routines_disabled: BoolWithLock,
    pub routines_require_authorization: u8,
    pub routines_dev_fee: u64,
    pub mr_enclave: [u8; 32],
    pub verification_status: u8,
    pub verification_timestamp: i64,
    pub valid_until: i64,
    pub _ebuf: [u8; 956],
}

impl Default for FunctionAccountData {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

unsafe impl bytemuck::Pod for FunctionAccountData {}
unsafe impl bytemuck::Zeroable for FunctionAccountData {}

impl anchor_lang::ZeroCopy for FunctionAccountData {}

impl Discriminator for FunctionAccountData {
    const DISCRIMINATOR: &'static [u8] = &FUNCTION_ACCOUNT_DISCRIMINATOR;
}

impl Owner for FunctionAccountData {
    fn owner() -> Pubkey {
        SWITCHBOARD_ATTESTATION_PROGRAM_ID
    }
}

impl FunctionAccountData {
    pub fn validate(&self, signer: &AccountInfo) -> Result<bool> {
        if self.enclave.mr_enclave == [0u8; 32] {
            return Ok(false);
        }
        if self.enclave.enclave_signer != signer.key() {
            return Ok(false);
        }
        Ok(self.enclave.is_verified(&Clock::get()?))
    }
}
