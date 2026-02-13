use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, MintTo};

declare_id!("DNwG53LMZXpSfn1VPqqb3Gs5R2sHjFWiVD36pR2xydzW"); // 替换 ID

#[program]
pub mod l3_faucet {
    use super::*;

    // 1. 初始化铸币厂 (Mint)
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Token Mint Initialized!");
        msg!("Mint Authority is: {}", ctx.accounts.mint.mint_authority.unwrap());
        Ok(())
    }

    // 2. 领水 (Drip)
    pub fn drip(ctx: Context<Drip>, amount: u64) -> Result<()> {
        // --- CPI (跨程序调用) 准备工作 ---
        
        // 我们要调用的目标指令是 token::mint_to
        let cpi_program = ctx.accounts.token_program.to_account_info();
        
        // 组装调用参数
        let cpi_accounts = MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.token_account.to_account_info(),
            authority: ctx.accounts.mint.to_account_info(), // Mint 本身既是数据也是 PDA 签名者
        };

        // PDA 签名种子
        // 这里的 seeds 必须跟下面 Context 里的 seeds 一致
        let seeds = &[
            b"mint".as_ref(),
            &[ctx.bumps.mint], // 这是一个自动生成的 bump，放在这里用于签名
        ];
        let signer = &[&seeds[..]];

        // 创建带签名的上下文 (CpiContext::new_with_signer)
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

        // 执行调用！
        token::mint_to(cpi_ctx, amount)?;
        
        msg!("Dripped {} tokens to user!", amount);
        Ok(())
    }
}

// --- Context 结构 ---

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        seeds = [b"mint"], // 这是一个 PDA，也是 Mint 的地址
        bump,
        payer = user,
        mint::decimals = 6,      // 代币精度
        mint::authority = mint,  // 关键！铸币权交给 Mint 账户自己 (PDA)
    )]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>, // 必须引入 Token Program
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct Drip<'info> {
    #[account(
        mut,
        seeds = [b"mint"], // 确保存取的是同一个 Mint
        bump,
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        // 这里只是检查 token_account 是否属于这个 mint
        constraint = token_account.mint == mint.key()
    )]
    pub token_account: Account<'info, TokenAccount>, // 用户的代币账户

    pub token_program: Program<'info, Token>,
}
