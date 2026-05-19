use anchor_lang::prelude::*;
use anchor_spl::{
  token_interface::{
    TokenInterface,
    Mint,
    TokenAccount,
    transfer_checked,
    CloseAccount,
    close_account,
    TransferChecked
  },
  associated_token::AssociatedToken
};
use crate::Escrow;

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct Take<'info> {
  #[account(mut)]
  pub signer: Signer<'info>, //taker as signer
  
  #[account(mut)]
  pub maker: SystemAccount<'info>,
  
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
    associated_token::mint = mint_b,
    associated_token::authority = signer,
    associated_token::token_program = token_program,
  )]
  pub taker_mint_ata_b: InterfaceAccount<'info, TokenAccount>,
  
  #[account(
    init_if_needed,
    payer = signer,
    associated_token::mint = mint_a,
    associated_token::authority = signer,
    associated_token::token_program = token_program,
  )]
  pub taker_mint_ata_a: InterfaceAccount<'info, TokenAccount>,
  
  #[account(
    init_if_needed,
    payer = signer,
    associated_token::mint = mint_b,
    associated_token::authority = maker,
    associated_token::token_program = token_program,
  )]
  pub maker_mint_ata_b: InterfaceAccount<'info, TokenAccount>,
  
  #[account(
    mut,
    close = maker,
    seeds = [
      b"escrow",
      maker.key().as_ref(),
      signer.key().as_ref(),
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

impl <'info> Take<'info> {
  pub fn handler(&self, id: u64) -> Result<()> {
    let maker_key = self.maker.key();
    let taker_key = self.signer.key();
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
          to: self.taker_mint_ata_a.to_account_info(),
          mint: self.mint_a.to_account_info(),
          authority: self.escrow.to_account_info()
        },
        &signer_seeds
      ),
      self.escrow.amount,
      self.mint_a.decimals
    )?;
    
    transfer_checked(
      CpiContext::new(
        self.token_program.key(),
        TransferChecked {
          from: self.taker_mint_ata_b.to_account_info(),
          to: self.maker_mint_ata_b.to_account_info(),
          mint: self.mint_b.to_account_info(),
          authority: self.escrow.to_account_info()
        }
      ),
      self.escrow.receive,
      self.mint_b.decimals
    )?;
    
    close_account(
      CpiContext::new_with_signer(
        self.token_program.key(),
        CloseAccount {
          account: self.vault.to_account_info(),
          destination: self.maker.to_account_info(),
          authority: self.escrow.to_account_info()
        },
        &signer_seeds
      )
    )?;
    
    Ok(())
  }
}