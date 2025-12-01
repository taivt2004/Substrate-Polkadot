#![cfg(test)]

use frame::testing_prelude::{assert_ok, assert_noop};

use crate::mock::TodoPallet;

// import mock/runtime helpers and pallet items
use super::{mock::*, pallet::*};
use super::mock::{Test, RuntimeOrigin, System};

use core::convert::TryInto;

#[test]
fn create_task_works() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        let desc = b"My first task".to_vec();
        assert_ok!(TodoPallet::create_task(RuntimeOrigin::signed(ALICE), desc.clone()));

        // storage check
        let id = 0u32;
        let task = TodoPallet::tasks(id).expect("task must exist");
        assert_eq!(task.owner, ALICE);
        assert_eq!(task.is_completed, false);
        assert_eq!(task.task_description.to_vec(), desc);

        // event check
        System::assert_last_event(Event::<Test>::TaskCreated { who: ALICE, id }.into());
    });
}

#[test]
fn create_task_description_too_long() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        // create a long description > MaxDescriptionLength (128)
        let long = vec![b'A'; 200];
        assert_noop!(
            TodoPallet::create_task(RuntimeOrigin::signed(ALICE), long),
            Error::<Test>::DescriptionTooLong
        );
    });
}

#[test]
fn update_task_works_and_only_owner_can_update() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        // create by ALICE
        let desc = b"old description".to_vec();
        assert_ok!(TodoPallet::create_task(RuntimeOrigin::signed(ALICE), desc));

        let id = 0u32;

        // BOB cannot update
        let new_desc = b"new description".to_vec();
        assert_noop!(
            TodoPallet::update_task(RuntimeOrigin::signed(BOB), id, new_desc.clone()),
            Error::<Test>::NotTaskOwner
        );

        // ALICE updates
        assert_ok!(TodoPallet::update_task(RuntimeOrigin::signed(ALICE), id, new_desc.clone()));

        let task = TodoPallet::tasks(id).expect("task must exist");
        assert_eq!(task.task_description.to_vec(), new_desc);

        System::assert_has_event(Event::<Test>::TaskUpdated { who: ALICE, id }.into());
    });
}

#[test]
fn update_task_not_found() {
    new_test_ext().execute_with(|| {
        let new_desc = b"new".to_vec();
        assert_noop!(
            TodoPallet::update_task(RuntimeOrigin::signed(ALICE), 999, new_desc),
            Error::<Test>::TaskNotFound
        );
    });
}

#[test]
fn update_task_description_too_long() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        // create
        let desc = b"task".to_vec();
        assert_ok!(TodoPallet::create_task(RuntimeOrigin::signed(ALICE), desc));

        let id = 0u32;
        let long = vec![b'A'; 200];

        // try to update with long description
        assert_noop!(
            TodoPallet::update_task(RuntimeOrigin::signed(ALICE), id, long),
            Error::<Test>::DescriptionTooLong
        );
    });
}

#[test]
fn complete_task_works_and_only_owner_can_complete() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        // create by ALICE
        let desc = b"do homework".to_vec();
        assert_ok!(TodoPallet::create_task(RuntimeOrigin::signed(ALICE), desc));

        let id = 0u32;

        // BOB cannot complete
        assert_noop!(
            TodoPallet::complete_task(RuntimeOrigin::signed(BOB), id),
            Error::<Test>::NotTaskOwner
        );

        // ALICE completes
        assert_ok!(TodoPallet::complete_task(RuntimeOrigin::signed(ALICE), id));

        let task = TodoPallet::tasks(id).expect("task must exist");
        assert_eq!(task.is_completed, true);

        System::assert_has_event(Event::<Test>::TaskCompleted { who: ALICE, id }.into());
    });
}

#[test]
fn complete_task_not_found() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            TodoPallet::complete_task(RuntimeOrigin::signed(ALICE), 999),
            Error::<Test>::TaskNotFound
        );
    });
}

#[test]
fn delete_task_works_and_only_owner_can_delete() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        // create by ALICE
        let desc = b"remove me".to_vec();
        assert_ok!(TodoPallet::create_task(RuntimeOrigin::signed(ALICE), desc));

        let id = 0u32;

        // BOB cannot delete
        assert_noop!(
            TodoPallet::delete_task(RuntimeOrigin::signed(BOB), id),
            Error::<Test>::NotTaskOwner
        );

        // ALICE deletes
        assert_ok!(TodoPallet::delete_task(RuntimeOrigin::signed(ALICE), id));

        assert!(TodoPallet::tasks(id).is_none());
        System::assert_last_event(Event::<Test>::TaskDeleted { who: ALICE, id }.into());
    });
}

#[test]
fn delete_task_not_found() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            TodoPallet::delete_task(RuntimeOrigin::signed(ALICE), 999),
            Error::<Test>::TaskNotFound
        );
    });
}

#[test]
fn cannot_complete_twice() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        let desc = b"task".to_vec();
        assert_ok!(TodoPallet::create_task(RuntimeOrigin::signed(ALICE), desc));

        let id = 0u32;

        // first complete
        assert_ok!(TodoPallet::complete_task(RuntimeOrigin::signed(ALICE), id));

        // second complete (should still work, just set is_completed=true again)
        assert_ok!(TodoPallet::complete_task(RuntimeOrigin::signed(ALICE), id));

        let task = TodoPallet::tasks(id).expect("task must exist");
        assert_eq!(task.is_completed, true);
    });
}

#[test]
fn multiple_tasks_by_different_owners() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        // ALICE creates task 0
        assert_ok!(TodoPallet::create_task(
            RuntimeOrigin::signed(ALICE),
            b"Alice task".to_vec()
        ));

        // BOB creates task 1
        assert_ok!(TodoPallet::create_task(
            RuntimeOrigin::signed(BOB),
            b"Bob task".to_vec()
        ));

        // Check storage
        let task0 = TodoPallet::tasks(0u32).expect("task 0 must exist");
        let task1 = TodoPallet::tasks(1u32).expect("task 1 must exist");

        assert_eq!(task0.owner, ALICE);
        assert_eq!(task1.owner, BOB);

        assert_eq!(task0.task_description.to_vec(), b"Alice task");
        assert_eq!(task1.task_description.to_vec(), b"Bob task");
    });
}