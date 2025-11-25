pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;

declare_id!("Afud3vbjgWYm8ySXuH1P1Ln5aDnbxDD2aZgYZpkeTMRG");

#[program]
pub mod sol_vault {
    use super::*;

    pub fn deposit(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
        deposit::handler(ctx, amount)
    }
    pub fn withdraw(ctx: Context<VaultAction>) -> Result<()> {
        withdraw::handler(ctx)
    }
}
