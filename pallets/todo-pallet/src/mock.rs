#![cfg(test)]

use crate as todo_pallet;
use frame::{
    deps::{frame_support::weights::constants::RocksDbWeight, frame_system::GenesisConfig},
    prelude::*,
    runtime::prelude::*,
    testing_prelude::*,
};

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
        RuntimeTask,
    )]
    pub struct Test;

    #[runtime::pallet_index(0)]
    pub type System = frame_system;

    #[runtime::pallet_index(1)]
    pub type TodoPallet = todo_pallet;
}

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Nonce = u64;
    type Block = Block;
    type BlockHashCount = ConstU64<250>;
    type DbWeight = RocksDbWeight;
}

// Constants used in tests
parameter_types! {
    pub const MaxDescriptionLength: u32 = 128;
}

impl todo_pallet::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type MaxDescriptionLength = MaxDescriptionLength;
}

// Helper accounts
pub const ALICE: u64 = 1;
pub const BOB: u64 = 2;

// Build genesis storage according to the mock runtime.
pub fn new_test_ext() -> TestExternalities {
    GenesisConfig::<Test>::default()
        .build_storage()
        .unwrap()
        .into()
}