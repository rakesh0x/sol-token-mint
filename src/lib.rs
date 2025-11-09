use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program::invoke,
    pubkey::Pubkey
};

use spl_token::instruction::mint_to;

entrypoint!(process_execution);

pub fn process_execution(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();

    let mint_authority = next_account_info(accounts_iter)?;
    let recepient_account = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let mint_account = next_account_info(accounts_iter)?;

    let amount = u64::from_le_bytes(instruction_data.try_into().unwrap());

    msg!("minting tokens ...", amount);

    let ix = mint_to(
        token_program.key,
        mint_account.key,
        mint_authority.key,
        recepient_account.key,
        &[],
        amount,
    )?;

    invoke(
        &ix,
        &[
            mint_account.clone(),
            token_program.clone(),
            mint_authority.clone(),
            recepient_account.clone(),
        ],
    )?;

    msg!("Mint successful");
    Ok(());
}

