use anchor_lang::prelude::*;
use anchor_spl::token::{self, CloseAccount, Mint, Token, TokenAccount, TransferChecked};
use anchor_spl::associated_token::AssociatedToken;

declare_id!("C5EvqLWyWQGY2kgJTe4BrEcY7nsoaYVaFSSMY4ZjMAyb"); // 记得替换 ID

#[program]
pub mod l4_escrow {
    use super::*;

    // 1. Alice 创建报价 (Make Offer)
    pub fn make_offer(
        ctx: Context<MakeOffer>,
        id: u64,             // 订单ID (防止冲突)
        token_a_offered_amount: u64, // Alice 愿意给多少 A
        token_b_wanted_amount: u64,  // Alice 想要多少 B
    ) -> Result<()> {
        // A. 将状态保存到 Escrow 账户
        let offer = &mut ctx.accounts.offer;
        offer.id = id;
        offer.maker = ctx.accounts.maker.key();
        offer.token_mint_a = ctx.accounts.token_mint_a.key();
        offer.token_mint_b = ctx.accounts.token_mint_b.key();
        offer.token_b_wanted_amount = token_b_wanted_amount;
        offer.bump = ctx.bumps.offer;

        // B. 把 Alice 的 Token A 转移到 Vault (保险箱)
        // 这里的 Vault 是一个 PDA 控制的 Token Account
        let transfer_accounts = TransferChecked {
            from: ctx.accounts.maker_token_account_a.to_account_info(),
            mint: ctx.accounts.token_mint_a.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
            authority: ctx.accounts.maker.to_account_info(),
        };
        
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_accounts,
        );

        token::transfer_checked(cpi_ctx, token_a_offered_amount, ctx.accounts.token_mint_a.decimals)?;

        Ok(())
    }

    // 2. Bob 接受报价 (Take Offer)
    pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
        let offer = &ctx.accounts.offer;

        // A. Bob 转 Token B 给 Alice (一手交钱)
        let transfer_accounts = TransferChecked {
            from: ctx.accounts.taker_token_account_b.to_account_info(),
            mint: ctx.accounts.token_mint_b.to_account_info(),
            to: ctx.accounts.maker_token_account_b.to_account_info(),
            authority: ctx.accounts.taker.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_accounts,
        );

        token::transfer_checked(cpi_ctx, offer.token_b_wanted_amount, ctx.accounts.token_mint_b.decimals)?;

        // B. Vault 转 Token A 给 Bob (一手交货)
        // Vault 是 PDA，所以需要签名
        let transfer_point = TransferChecked {
            from: ctx.accounts.vault.to_account_info(),
            mint: ctx.accounts.token_mint_a.to_account_info(),
            to: ctx.accounts.taker_token_account_a.to_account_info(),
            authority: ctx.accounts.offer.to_account_info(), // Offer 账户本身控制 Vault
        };

        let seeds = &[
            b"offer",
            offer.maker.as_ref(),
            &offer.id.to_le_bytes()[..],
            &[offer.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        let cpi_ctx_vault = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_point,
            signer_seeds,
        );

        // 把 Vault 里所有的钱都给 Bob
        let vault_balance = ctx.accounts.vault.amount;
        token::transfer_checked(cpi_ctx_vault, vault_balance, ctx.accounts.token_mint_a.decimals)?;

        // C. 关闭 Vault 账户 (回收租金给 Alice)
        let close_accounts = CloseAccount {
            account: ctx.accounts.vault.to_account_info(),
            destination: ctx.accounts.maker.to_account_info(), // 租金退给 Alice
            authority: ctx.accounts.offer.to_account_info(),
        };
        
        let cpi_close_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            close_accounts,
            signer_seeds,
        );
        
        token::close_account(cpi_close_ctx)?;

        Ok(())
    }
}

// --- 数据结构 ---

#[account]
pub struct Offer {
    pub id: u64,
    pub maker: Pubkey,
    pub token_mint_a: Pubkey,
    pub token_mint_b: Pubkey,
    pub token_b_wanted_amount: u64,
    pub bump: u8,
}

// --- 上下文验证 ---

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct MakeOffer<'info> {
    #[account(
        init,
        payer = maker,
        space = 8 + 8 + 32 + 32 + 32 + 8 + 1,
        seeds = [b"offer", maker.key().as_ref(), id.to_le_bytes().as_ref()],
        bump
    )]
    pub offer: Account<'info, Offer>, // 这个账户存储交易信息，同时它也是 Vault 的 Owner (PDA)

    #[account(
        init,
        payer = maker,
        associated_token::mint = token_mint_a,
        associated_token::authority = offer, // 关键：Vault 的主人是 Offer 这个 PDA
    )]
    pub vault: Account<'info, TokenAccount>, // 真正的保险箱，存 Token A

    #[account(mut)]
    pub maker: Signer<'info>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = maker,
    )]
    pub maker_token_account_a: Account<'info, TokenAccount>, // Alice 自己的钱包

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

#[derive(Accounts)]
pub struct TakeOffer<'info> {
    #[account(mut)]
    pub taker: Signer<'info>, // Bob

    #[account(mut)]
    pub maker: SystemAccount<'info>, // Alice (只需要收回租金，不需要签名)

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        mut,
        close = maker, // 交易完成后，关闭 Offer 账户，租金退给 Maker
        seeds = [b"offer", maker.key().as_ref(), offer.id.to_le_bytes().as_ref()],
        bump = offer.bump,
        has_one = maker,
        has_one = token_mint_a,
        has_one = token_mint_b,
    )]
    pub offer: Account<'info, Offer>,

    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = offer,
    )]
    pub vault: Account<'info, TokenAccount>, // 存着 A 的保险箱

    #[account(
        mut,
        associated_token::mint = token_mint_b,
        associated_token::authority = maker,
    )]
    pub maker_token_account_b: Account<'info, TokenAccount>, // Alice 收 B 的账户

    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = taker,
    )]
    pub taker_token_account_a: Account<'info, TokenAccount>, // Bob 收 A 的账户

    #[account(
        mut,
        associated_token::mint = token_mint_b,
        associated_token::authority = taker,
    )]
    pub taker_token_account_b: Account<'info, TokenAccount>, // Bob 付 B 的账户

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
