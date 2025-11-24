use solana_program::{account_info::{ next_account_info, AccountInfo}, entrypoint::process_instruction};

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8]
) -> ProgramResult {
    let iter = &mut accounts.iter();
    let pda = next_account_info(iter)?;
    let user_account = next_account_info(iter)?;
    let system_account = next_account_info(iter)?;

}