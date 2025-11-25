use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{error::VaultError, VaultAction};

pub fn handler(ctx: Context<VaultAction>) -> Result<()> {
    let vault = &mut ctx.accounts.vault_account;

    // Check if vault has any lamports
    require_neq!(vault.lamports(), 0, VaultError::InvalidAmount);

    let transfer_accounts = Transfer {
        from: vault.to_account_info(),
        to: ctx.accounts.signer.to_account_info(),
    };

    let seeds: &[&[&[u8]]] = &[&[
        b"vault".as_ref(),
        ctx.accounts.signer.key.as_ref(),
        &[ctx.bumps.vault_account],
    ]];

    let system_program = ctx.accounts.system_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(system_program, transfer_accounts, seeds);

    transfer(cpi_ctx, vault.lamports())?;

    msg!("Withdrew {:?} lamports from vault", vault.lamports());

    Ok(())
}
