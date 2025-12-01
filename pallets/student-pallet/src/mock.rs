#![cfg(test)]

use crate as student_pallet;
use frame::{prelude::*, runtime::prelude::*, testing_prelude::*};

type Block = frame_system::mocking::MockBlock<Test>;

// Configure a mock runtime to test the pallet.
#[frame_construct_runtime]
mod runtime {
    #[runtime::runtime]
    #[runtime::derive(
        RuntimeCall,
        RuntimeEvent,
        RuntimeError,
        RuntimeOrigin,
        RuntimeFreezeReason,
        RuntimeHoldReason,
        RuntimeSlashReason,
        RuntimeLockId,
        RuntimeTask
    )]
    pub struct Test;

    #[runtime::pallet_index(0)]
    pub type System = frame_system;

    #[runtime::pallet_index(1)]
    pub type StudentPallet = student_pallet;
}

// System pallet configuration using derive_impl helper
#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
}

// Constants used in tests
parameter_types! {
    pub const MaxNameLength: u32 = 64;
    pub const MaxStudents: u32 = 100;
}

// student_pallet::Config implementation for the mock runtime
impl student_pallet::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type MaxNameLength = MaxNameLength;
    type MaxStudents = MaxStudents;
}

// Test externalities initialization
pub fn new_test_ext() -> TestExternalities {
    frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .unwrap()
        .into()
}

// Common test accounts
pub const ALICE: u64 = 1;
pub const BOB: u64 = 2;