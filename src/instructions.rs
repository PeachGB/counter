use borsh::BorshDeserialize;
use borsh_derive;
use solana_program::program_error::ProgramError;

#[derive(Debug, borsh_derive::BorshSerialize, borsh_derive::BorshDeserialize)]
pub struct UpdateValue {
    pub value: u32,
}

pub enum CounterInstructions {
    Increment(UpdateValue),
    Decrement(UpdateValue),
    Update(UpdateValue),
    Reset,
}

impl CounterInstructions {
    pub fn unpack(input: &[u8]) -> Result<Self, ProgramError> {
        let (&variant, rest) = input
            .split_first()
            .ok_or(ProgramError::InvalidInstructionData)?;
        Ok(match variant {
            0 => Self::Increment(UpdateValue::try_from_slice(rest).unwrap()),
            1 => Self::Decrement(UpdateValue::try_from_slice(rest).unwrap()),
            2 => Self::Update(UpdateValue::try_from_slice(rest).unwrap()),
            3 => Self::Reset,
            _ => return Err(ProgramError::InvalidInstructionData),
        })
    }
}
