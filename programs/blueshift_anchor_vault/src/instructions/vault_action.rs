use crate::constants::VAULT_SEED;
use crate::error::VaultError;
use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

#[derive(Accounts)]
pub struct VaultAction<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_SEED, signer.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn deposit(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
    // Ensure vault is empty before depositing
    require_eq!(
        ctx.accounts.vault.lamports(),
        0,
        VaultError::VaultAlreadyExists
    );

    // Ensure deposit amount exceeds rent-exempt minimum
    require_gt!(
        amount,
        Rent::get()?.minimum_balance(0),
        VaultError::InvalidAmount
    );

    // Transfer SOL from signer to vault via CPI
    transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.signer.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        ),
        amount,
    )?;

    msg!(
        "Deposited {} lamports to vault for user {}",
        amount,
        ctx.accounts.signer.key()
    );

    Ok(())
}

pub fn withdraw(ctx: Context<VaultAction>) -> Result<()> {
    // Ensure vault has funds to withdraw
    require_neq!(ctx.accounts.vault.lamports(), 0, VaultError::InvalidAmount);

    // Build PDA signer seeds for vault authority
    let signer_key = ctx.accounts.signer.key();
    let signer_seeds: &[&[u8]] = &[VAULT_SEED, signer_key.as_ref(), &[ctx.bumps.vault]];

    let vault_balance = ctx.accounts.vault.lamports();

    // Transfer all SOL from vault back to signer via CPI with PDA signing
    transfer(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.signer.to_account_info(),
            },
            &[signer_seeds],
        ),
        vault_balance,
    )?;

    msg!(
        "Withdrew {} lamports from vault for user {}",
        vault_balance,
        ctx.accounts.signer.key()
    );

    Ok(())
}
