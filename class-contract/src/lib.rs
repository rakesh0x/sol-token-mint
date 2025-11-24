use solana_program::{account_info::{ next_account_info, createAccount, AccountInfo}, entrypoint::process_instruction};

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8]
) -> ProgramResult {
    let iter = &mut accounts.iter();
    let pda = next_account_info(iter)?;
    let user_account = next_account_info(iter)?;
    let system_account = next_account_info(iter)?;

    // seed + pubkey + bump for pda

    let seed = &[user_account.key.as_ref(), b"user"];

    let instruction = createAccount(
        user_account.key,
        pda.key,
        100000000,
        8,
        system_account.key
    );

    invoke_signed(instruction)

}