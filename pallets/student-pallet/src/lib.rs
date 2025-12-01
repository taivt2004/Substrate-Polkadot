#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod test;


use frame::prelude::*;
 
use scale_info::prelude::vec::Vec;
    


// ──────────────────────────────────────────────────
// ──────────────── PALLET CHÍNH ───────────────────
// ──────────────────────────────────────────────────
#[frame::pallet(dev_mode)]
pub mod pallet {

    use super::*;

    #[pallet::config]
    pub trait Config: frame_system::Config {
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        #[pallet::constant]
        type MaxNameLength: Get<u32>;

        #[pallet::constant]
        type MaxStudents: Get<u32>;
    }

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    // ───── STORAGE ─────
    #[pallet::storage]
    #[pallet::getter(fn total_students)]
    pub type TotalStudents<T> = StorageValue<_, u32, ValueQuery>;

    #[pallet::storage]
    #[pallet::getter(fn student_of)]
    pub type StudentOf<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, StudentInfo<T>, OptionQuery>;

    // Dùng CountedStorageMap để dễ benchmark và iterate
    #[pallet::storage]
    #[pallet::getter(fn all_students_count)]
    pub type AllStudents<T: Config> =
        CountedStorageMap<_, Blake2_128Concat, T::AccountId, StudentInfo<T>, OptionQuery>;

    // ───── DATA STRUCT ─────
    #[derive(Encode, Decode, Clone, PartialEq, Eq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
    #[scale_info(skip_type_params(T))]
    pub struct StudentInfo<T: Config> {
        pub name: BoundedVec<u8, T::MaxNameLength>,
        pub age: u8,
        pub is_active: bool,
    }
    
    // ───── EVENT ─────
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        StudentRegistered {
            who: T::AccountId,
            name: BoundedVec<u8, T::MaxNameLength>,
        },
        StudentUpdated {
            who: T::AccountId,
        },
        StudentRemoved {
            who: T::AccountId,
        },
    }

    // ───── ERROR ─────
    #[pallet::error]
    pub enum Error<T> {
        NameTooLong,
        StudentNotFound,
        AlreadyRegistered,
        TooManyStudents,
        AgeOverflow,
    }

    // ───── DISPATCHABLE CALLS ───── 
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        #[pallet::call_index(0)]
        #[pallet::weight(10_000)]
        pub fn register_student(origin: OriginFor<T>, name: Vec<u8>, age: u8) -> DispatchResult {
            let who = ensure_signed(origin)?;

            ensure!(
                !StudentOf::<T>::contains_key(&who),
                Error::<T>::AlreadyRegistered
            );

            let name_bounded: BoundedVec<u8, T::MaxNameLength> =
                name.try_into().map_err(|_| Error::<T>::NameTooLong)?;
            let total = TotalStudents::<T>::get();
            ensure!(total < T::MaxStudents::get(), Error::<T>::TooManyStudents);

            let info = StudentInfo::<T> {
                name: name_bounded.clone(),
                age,
                is_active: true,
            };

            StudentOf::<T>::insert(&who, &info);
            AllStudents::<T>::insert(&who, &info);
            TotalStudents::<T>::put(total + 1);

            Self::deposit_event(Event::StudentRegistered {
                who,
                name: name_bounded,
            });
            Ok(())
        }

        #[pallet::call_index(1)]
        #[pallet::weight(10_000)]
        pub fn update_student(
            origin: OriginFor<T>,
            new_name: Vec<u8>,
            new_age: u8,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;
            let mut info = StudentOf::<T>::get(&who).ok_or(Error::<T>::StudentNotFound)?;

            info.name = new_name.try_into().map_err(|_| Error::<T>::NameTooLong)?;
            info.age = new_age;

            StudentOf::<T>::insert(&who, &info);    
            AllStudents::<T>::insert(&who, &info);
            
            Self::deposit_event(Event::StudentUpdated { who });
            Ok(())
        }

        #[pallet::call_index(2)]
        #[pallet::weight(10_000)]
        pub fn remove_student(origin: OriginFor<T>) -> DispatchResult {
            let who = ensure_signed(origin)?;
            ensure!(
                StudentOf::<T>::contains_key(&who),
                Error::<T>::StudentNotFound
            );

            StudentOf::<T>::remove(&who);
            AllStudents::<T>::remove(&who);
            TotalStudents::<T>::mutate(|n| *n = n.saturating_sub(1));

            Self::deposit_event(Event::StudentRemoved { who });
            Ok(())
        }

        #[pallet::call_index(3)]
        #[pallet::weight(10_000)]
        pub fn increment_age(origin: OriginFor<T>) -> DispatchResult {
            let who = ensure_signed(origin)?;
            
            let mut info = StudentOf::<T>::get(&who).ok_or(Error::<T>::StudentNotFound)?;

            info.age = info.age.checked_add(1).ok_or(Error::<T>::AgeOverflow)?;

            StudentOf::<T>::insert(&who, &info);
            AllStudents::<T>::insert(&who, &info);

            Self::deposit_event(Event::StudentUpdated { who });
            Ok(())
        }
    }
}

