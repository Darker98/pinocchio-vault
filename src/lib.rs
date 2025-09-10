#![no_std]
#![allow(unexpected_cfgs)]

use pinocchio::{account_info::AccountInfo, entrypoint, nostd_panic_handler, program_error::ProgramError, pubkey::Pubkey, ProgramResult};

use crate::instructions::{Deposit, Withdraw};

pub mod instructions;

pub const ID: Pubkey = [
    0x0f, 0x1e, 0x7b, 0x3a, 0x4c, 0x5d, 0x6e, 0x7f, 
    0x8a, 0x9b, 0xac, 0xbd, 0xce, 0xdf, 0xe0, 0xf1, 
    0x12, 0x23, 0x34, 0x45, 0x56, 0x67, 0x78, 0x89, 
    0x9a, 0xab, 0xbc, 0xcd, 0xde, 0xef, 0xf0, 0x01,
];

entrypoint!(process_instruction);
nostd_panic_handler!();

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    match instruction_data.split_first() {
        Some((Deposit::DISCRIMINATOR, data)) => Deposit::try_from((data, accounts))?.process(),
        Some((Withdraw::DISCRIMINATOR, _)) => Withdraw::try_from(accounts)?.process(),
        _ => Err(ProgramError::InvalidInstructionData)
    }
}