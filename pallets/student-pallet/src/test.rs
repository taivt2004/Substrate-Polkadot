#![cfg(test)]

use frame::testing_prelude::{assert_ok, assert_noop};

use crate::mock::StudentPallet;

// Import từ pallet
use super::{mock::*, pallet::*};

// Import các type quan trọng từ mock runtime
use super::mock::{Test, RuntimeOrigin, System};

// TryInto
use core::convert::TryInto;


#[test]
fn register_student_works() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        let name = b"Nguyen Van A".to_vec();

        assert_ok!(StudentPallet::register_student(
            RuntimeOrigin::signed(ALICE),
            name.clone(),
            20
        ));

        // Kiểm tra storage
        assert_eq!(StudentPallet::total_students(), 1);
        let info = StudentPallet::student_of(ALICE).unwrap();
        assert_eq!(info.age, 20);
        assert_eq!(info.is_active, true);
        assert_eq!(info.name.to_vec(), name);

        // Kiểm tra event: chuyển Vec -> BoundedVec bằng try_into()
        let expected_name = name.clone().try_into().unwrap();
        System::assert_last_event(Event::StudentRegistered {
            who: ALICE,
            name: expected_name,
        }.into());
    });
}

#[test]
fn cannot_register_twice() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        assert_ok!(StudentPallet::register_student(
            RuntimeOrigin::signed(ALICE),
            b"Alice".to_vec(),
            25
        ));

        assert_noop!(
            StudentPallet::register_student(
                RuntimeOrigin::signed(ALICE),
                b"Alice Again".to_vec(),
                26
            ),
            Error::<Test>::AlreadyRegistered
        );
    });
}

#[test]
fn name_too_long_is_rejected() {
    new_test_ext().execute_with(|| {
        let long_name = vec![b'A'; 100]; // vượt quá MaxNameLength = 64

        assert_noop!(
            StudentPallet::register_student(
                RuntimeOrigin::signed(ALICE),
                long_name,
                18
            ),
            Error::<Test>::NameTooLong
        );
    });
}

#[test]
fn update_student_works() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        assert_ok!(StudentPallet::register_student(
            RuntimeOrigin::signed(BOB),
            b"Bob".to_vec(),
            22
        ));

        assert_ok!(StudentPallet::update_student(
            RuntimeOrigin::signed(BOB),
            b"Bob Updated".to_vec(),
            23
        ));

        let info = StudentPallet::student_of(BOB).unwrap();
        assert_eq!(info.name.to_vec(), b"Bob Updated");
        assert_eq!(info.age, 23);

        System::assert_has_event(Event::StudentUpdated { who: BOB }.into());
    });
}

#[test]
fn remove_student_works() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        assert_ok!(StudentPallet::register_student(
            RuntimeOrigin::signed(ALICE),
            b"Alice".to_vec(),
            21  
        ));

        assert_ok!(StudentPallet::remove_student(RuntimeOrigin::signed(ALICE)));

        assert_eq!(StudentPallet::total_students(), 0);
        assert!(!StudentOf::<Test>::contains_key(ALICE));

        System::assert_last_event(Event::StudentRemoved { who: ALICE }.into());
    });
}

#[test]
fn cannot_update_nonexistent_student() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            StudentPallet::update_student(
                RuntimeOrigin::signed(ALICE),
                b"Ghost".to_vec(),
                99
            ),
            Error::<Test>::StudentNotFound
        );
    });
}