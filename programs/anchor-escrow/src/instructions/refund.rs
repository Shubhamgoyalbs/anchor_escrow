use anchor_lang::prelude::*;
use anchor_spl::{
  token_interface::{
    TokenInterface,
    Mint,
    TokenAccount,
    close_account,
    CloseAccount,
    transfer_checked,
    TransferChecked
  },
  associated_token::AssociatedToken
};
use crate::Escrow;

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct Refund<'info> {
  #[account(mut)]
  pub signer: Signer<'info>,
  
  pub taker: SystemAccount<'info>,
  
  #[account(
    mint::token_program = token_program
  )]
  pub mint_a: InterfaceAccount<'info, Mint>,
  
  #[account(
    mut,
    associated_token::mint = mint_a,
    associated_token::authority = signer,
    associated_token::token_program = token_program,
  )]
  pub maker_mint_ata_a: InterfaceAccount<'info, TokenAccount>,
  
  #[account(
    mut,
    close = signer,
    seeds = [
      b"escrow",
      signer.key().as_ref(),
      taker.key().as_ref(),
      id.to_le_bytes().as_ref()
    ],
    bump = escrow.bump
  )]
  pub escrow: Account<'info, Escrow>,
  
  #[account(
    mut,
    associated_token::mint = mint_a,
    associated_token::authority = escrow,
    associated_token::token_program = token_program,
  )]
  pub vault: InterfaceAccount<'info, TokenAccount>,
  
  pub system_program: Program<'info, System>,
  
  pub token_program: Interface<'info, TokenInterface>,
  
  pub associated_token_program: Program<'info, AssociatedToken>,
}

impl <'info> Refund<'info> {
  pub fn handler(&self, id: u64) -> Result<()> {
    let maker_key = self.signer.key();
    let taker_key = self.taker.key();
    let id_bytes = id.to_le_bytes();
    
    let seeds = &[
      b"escrow",
      maker_key.as_ref(),
      taker_key.as_ref(),
      id_bytes.as_ref(),
      &[
        self.escrow.bump
      ]
    ];
    
    let signer_seeds = [&seeds[..]];
    
    transfer_checked(
      CpiContext::new_with_signer(
        self.token_program.key(),
        TransferChecked {
          from: self.vault.to_account_info(),
          to: self.maker_mint_ata_a.to_account_info(),
          mint: self.mint_a.to_account_info(),
          authority: self.escrow.to_account_info()
        },
        &signer_seeds
      ),
      self.escrow.amount,
      self.mint_a.decimals
    )?;
    
    close_account(
      CpiContext::new_with_signer(
        self.token_program.key(),
        CloseAccount {
          account: self.vault.to_account_info(),
          destination: self.signer.to_account_info(),
          authority: self.escrow.to_account_info()
        },
        &signer_seeds
      )
    )?;
    
    Ok(())
  }
}