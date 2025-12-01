#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

use frame::prelude::*;
use scale_info::prelude::vec::Vec;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

#[frame::pallet]
pub mod pallet {


    use super::*;

    #[pallet::config]
    pub trait Config: frame_system::Config {
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
        
        #[pallet::constant]
        type MaxDescriptionLength: Get<u32>;
        
    }


    // Task struct stored on-chain
    #[derive(Encode, Decode, Clone, PartialEq, Eq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
    #[scale_info(skip_type_params(T))]
    pub struct TaskInfo<T: Config> {
        pub task_description: BoundedVec<u8, T::MaxDescriptionLength>,
        pub is_completed: bool,
        pub owner: T::AccountId,
    }

    #[pallet::storage]
    #[pallet::getter(fn next_task_id)]
    pub type NextTaskId<T> = StorageValue<_, u32, ValueQuery>;

    #[pallet::storage]
    #[pallet::getter(fn tasks)]
    pub type Tasks<T: Config> = StorageMap<_, Blake2_128Concat, u32, TaskInfo<T>, OptionQuery>;


    // ───── PALLET STRUCT ─────
    #[pallet::pallet]
    pub struct Pallet<T>(_);




    //EVENTS
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        TaskCreated { who: T::AccountId, id: u32 },
        TaskCompleted { who: T::AccountId, id: u32 },
        TaskDeleted { who: T::AccountId, id: u32 },
        TaskUpdated { who: T::AccountId, id: u32 },
    }

    //ERRORS
    #[pallet::error]
    pub enum Error<T> {
        TaskNotFound,
        NotTaskOwner,
        MaxTasksReached,
        DescriptionTooLong
    }

    //DISPATCHABLE FUNCTIONS
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        #[pallet::call_index(0)]
        #[pallet::weight(10_000)]
        pub fn create_task(origin: OriginFor<T>, task_description: Vec<u8>) -> DispatchResult {
           let who = ensure_signed(origin)?;

            let desc_bounded: BoundedVec<u8, T::MaxDescriptionLength> =
                task_description.try_into().map_err(|_| Error::<T>::DescriptionTooLong)?;
            
            let id = NextTaskId::<T>::get();

            let task = TaskInfo::<T> {
                task_description: desc_bounded,
                is_completed: false,
                owner: who.clone(),
            };

            Tasks::<T>::insert(id, task);
            NextTaskId::<T>::put(id.saturating_add(1));

            Self::deposit_event(Event::TaskCreated { who, id });
            Ok(())
        }

        #[pallet::call_index(1)]
        #[pallet::weight(10_000)]
        pub fn update_task(
            origin: OriginFor<T>,
            id: u32,
            new_description: Vec<u8>,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let mut task = Tasks::<T>::get(id).ok_or(Error::<T>::TaskNotFound)?;
            ensure!(task.owner == who, Error::<T>::NotTaskOwner);

            let desc_bounded: BoundedVec<u8, T::MaxDescriptionLength> =
                new_description.try_into().map_err(|_| Error::<T>::DescriptionTooLong)?;

            task.task_description = desc_bounded;
            Tasks::<T>::insert(id, task);

            Self::deposit_event(Event::TaskUpdated { who, id });
            Ok(())
        }

        #[pallet::call_index(2)]
        #[pallet::weight(10_000)]
        pub fn complete_task(origin: OriginFor<T>, id: u32) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let mut task = Tasks::<T>::get(id).ok_or(Error::<T>::TaskNotFound)?;
            ensure!(task.owner == who, Error::<T>::NotTaskOwner);

            task.is_completed = true;
            Tasks::<T>::insert(id, task);

            Self::deposit_event(Event::TaskCompleted { who, id });
            Ok(())
        }

        #[pallet::call_index(3)]
        #[pallet::weight(10_000)]
        pub fn delete_task(origin: OriginFor<T>, id: u32) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let task = Tasks::<T>::get(id).ok_or(Error::<T>::TaskNotFound)?;
            ensure!(task.owner == who, Error::<T>::NotTaskOwner);

            Tasks::<T>::remove(id);

            Self::deposit_event(Event::TaskDeleted { who, id });
            Ok(())
        }
    }
}