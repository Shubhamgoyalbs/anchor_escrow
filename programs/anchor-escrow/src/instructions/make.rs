use anchor_lang::prelude::*;
use anchor_spl::{
  token_interface::{
    TokenInterface,
    Mint,
    TokenAccount,
    transfer_checked,
    TransferChecked
  },
  associated_token::AssociatedToken
};
use crate::state::Escrow;

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct Make<'info> {
  #[account(mut)]
  pub signer: Signer<'info>,
  
  pub taker: SystemAccount<'info>,
  
  #[account(
    mint::token_program = token_program
  )]
  pub mint_a: InterfaceAccount<'info, Mint>,
  
  #[account(
    mint::token_program = token_program,
  )]
  pub mint_b: InterfaceAccount<'info, Mint>,
  
  #[account(
    mut,
    associated_token::mint = mint_a,
    associated_token::authority = signer,
    associated_token::token_program = token_program,
  )]
  pub maker_mint_ata_a: InterfaceAccount<'info, TokenAccount>,
  
  #[account(
    init,
    payer = signer,
    space = 8 + Escrow::INIT_SPACE,
    seeds = [
      b"escrow",
      signer.key().as_ref(),
      taker.key().as_ref(),
      id.to_le_bytes().as_ref()
    ],
    bump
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

impl <'info> Make<'info> {
  pub fn handler(&mut self, bump: u8, receive: u64,amount: u64, id: u64) -> Result<()> {
    transfer_checked(
      CpiContext::new(
        self.token_program.key(),
        TransferChecked {
          mint: self.mint_a.to_account_info(),
          from: self.maker_mint_ata_a.to_account_info(),
          to: self.vault.to_account_info(),
          authority: self.signer.to_account_info()
        }
      ),
      amount,
      self.mint_a.decimals
    )?;
    
    self.escrow.id = id;
    self.escrow.mint_a = self.mint_a.key();
    self.escrow.mint_b = self.mint_b.key();
    self.escrow.bump = bump;
    self.escrow.amount = amount;
    self.escrow.receive = receive;
    self.escrow.maker = self.signer.key();
    
    Ok(())
  }
}