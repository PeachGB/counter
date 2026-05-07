use borsh::{BorshDeserialize, BorshSerialize};
use borsh_derive;
use solana_program::{
    account_info::AccountInfo, account_info::next_account_info, entrypoint,
    entrypoint::ProgramResult, msg, program_error::ProgramError, pubkey::Pubkey,
};
pub mod instructions;
use crate::instructions::CounterInstructions;

#[derive(Debug, borsh_derive::BorshDeserialize, borsh_derive::BorshSerialize)]
pub struct CounterAccount {
    pub counter: u32,
}

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Counter program entry point");

    let instructions: CounterInstructions = CounterInstructions::unpack(instruction_data)?;
    let accounts_iter = &mut accounts.iter();
    let account = next_account_info(accounts_iter)?;

    let mut counter_account = CounterAccount::try_from_slice(&account.data.borrow())?;

    match instructions {
        CounterInstructions::Increment(update) => counter_account.counter += update.value,
        CounterInstructions::Decrement(update) => {
            counter_account.counter = if counter_account.counter >= update.value {
                counter_account.counter - update.value
            } else {
                0
            };
        }
        CounterInstructions::Update(update) => counter_account.counter = update.value,
        CounterInstructions::Reset => counter_account.counter = 0,
    }
    counter_account.serialize(&mut &mut account.data.borrow_mut()[..])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_program::clock::Epoch;
    use std::{mem, process};

    #[test]
    fn test_counter() {
        let program_id = Pubkey::default();
        let key = Pubkey::default();
        let mut lamports = 0;
        let mut data = vec![0; mem::size_of::<u32>()];
        let owner = Pubkey::default();

        let accounts = vec![AccountInfo::new(
            &key,
            false,
            true,
            &mut lamports,
            &mut data,
            &owner,
            false,
            Epoch::default(),
        )];

        let mut increment_data: Vec<u8> = vec![0];
        let mut decrement_data: Vec<u8> = vec![1];
        let mut decrement_underflow_data: Vec<u8> = vec![1];
        let mut update_data: Vec<u8> = vec![2];
        let reset_data: Vec<u8> = vec![3];

        let increment_value: u32 = 6;
        let decrement_value: u32 = 2;
        let decrement_underflow: u32 = 9999;
        let update_value: u32 = 4;

        increment_data.extend_from_slice(&increment_value.to_le_bytes());
        decrement_data.extend_from_slice(&decrement_value.to_le_bytes());
        decrement_underflow_data.extend_from_slice(&decrement_underflow.to_le_bytes());
        update_data.extend_from_slice(&update_value.to_le_bytes());

        process_instruction(&program_id, &accounts, &increment_data).unwrap();

        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            6
        );
        process_instruction(&program_id, &accounts, &decrement_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            6 - 2
        );
        process_instruction(&program_id, &accounts, &decrement_underflow_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            0
        );
        process_instruction(&program_id, &accounts, &update_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            4
        );
        process_instruction(&program_id, &accounts, &reset_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            0
        );
    }
}
