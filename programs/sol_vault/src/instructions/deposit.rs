use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{error::VaultError, VaultAction};

pub fn handler(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault_account;

    // ensure the vault is empty
    require!(vault.lamports() == 0u64, VaultError::VaultAlreadyExists);

    // ensure the deposit amount exceeds the rent-exempt minimum for the system account
    let rent = Rent::get()?.minimum_balance(0);
    require!(amount >= rent, VaultError::InvalidAmount);

    let transfer_accounts = Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: vault.to_account_info(),
    };

    let system_program = ctx.accounts.system_program.to_account_info();
    let cpi_ctx = CpiContext::new(system_program, transfer_accounts);

    transfer(cpi_ctx, amount)?;

    msg!("Created vault with {:?} lamports", amount);

    Ok(())
}
