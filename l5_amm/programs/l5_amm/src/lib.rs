use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
use anchor_spl::associated_token::AssociatedToken; // 记得引用这个！

declare_id!("2zUpCrE7ZFJachRQVVXHmQXcbRNZzmhVB45SGfk2Y52D"); // 后面记得替换

#[program]
pub mod l5_amm {
    use super::*;

    // 1. 初始化池子
    pub fn initialize(ctx: Context<Initialize>, seed: u64) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.authority = ctx.accounts.authority.key();
        pool.mint_a = ctx.accounts.mint_a.key();
        pool.mint_b = ctx.accounts.mint_b.key();
        pool.seed = seed;
        pool.bump = ctx.bumps.pool;
        msg!("Pool initialized!");
        Ok(())
    }

    // 2. 提供流动性 (简单版：直接存币，不算份额)
    pub fn deposit(ctx: Context<Deposit>, amount_a: u64, amount_b: u64) -> Result<()> {
        // 存 Token A
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.provider_a.to_account_info(),
                    to: ctx.accounts.vault_a.to_account_info(),
                    authority: ctx.accounts.provider.to_account_info(),
                },
            ),
            amount_a,
        )?;

        // 存 Token B
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.provider_b.to_account_info(),
                    to: ctx.accounts.vault_b.to_account_info(),
                    authority: ctx.accounts.provider.to_account_info(),
                },
            ),
            amount_b,
        )?;

        msg!("Liquidity deposited: A={}, B={}", amount_a, amount_b);
        Ok(())
    }

    // 3. 交易 Swap (核心逻辑)
    // style: 0 = A换B, 1 = B换A
    pub fn swap(ctx: Context<Swap>, amount_in: u64, style: u64) -> Result<()> {
        let pool = &ctx.accounts.pool;

        // 获取当前池子里的余额 (Reserves)
        let amount_a_before = ctx.accounts.vault_a.amount;
        let amount_b_before = ctx.accounts.vault_b.amount;

        // 核心数学公式：Constant Product (x * y = k)
        // k = a_before * b_before
        // (a_before + in) * (b_before - out) = k
        // out = b_before - (k / (a_before + in))

        // 为了防止精度丢失，我们使用 u128 进行计算
        let k = (amount_a_before as u128) * (amount_b_before as u128);
        
        let amount_out: u64;

        if style == 0 {
            // A 换 B
            // 输入 A，池子 A 变多 (amount_a_before + amount_in)
            let new_a = (amount_a_before as u128) + (amount_in as u128);
            // 计算新的 B 应该是多少
            let new_b = k / new_a; 
            // 吐出来的 B = 旧 B - 新 B
            amount_out = (amount_b_before as u64) - (new_b as u64);

            // 执行转账：用户 -> Vault A
            token::transfer(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.user_a.to_account_info(),
                        to: ctx.accounts.vault_a.to_account_info(),
                        authority: ctx.accounts.user.to_account_info(),
                    },
                ),
                amount_in,
            )?;

            // 执行转账：Vault B -> 用户 (需要 PDA 签名)
            let seeds = &[
                b"pool",
                pool.mint_a.as_ref(),
                pool.mint_b.as_ref(),
                &pool.seed.to_le_bytes(),
                &[pool.bump],
            ];
            let signer = &[&seeds[..]];

            token::transfer(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.vault_b.to_account_info(),
                        to: ctx.accounts.user_b.to_account_info(),
                        authority: ctx.accounts.pool.to_account_info(),
                    },
                    signer,
                ),
                amount_out,
            )?;

        } else {
            // B 换 A (逻辑同上，反过来)
            let new_b = (amount_b_before as u128) + (amount_in as u128);
            let new_a = k / new_b;
            amount_out = (amount_a_before as u64) - (new_a as u64);

            // 用户给 B
            token::transfer(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.user_b.to_account_info(),
                        to: ctx.accounts.vault_b.to_account_info(),
                        authority: ctx.accounts.user.to_account_info(),
                    },
                ),
                amount_in,
            )?;

            // Vault 给 A
            let seeds = &[
                b"pool",
                pool.mint_a.as_ref(),
                pool.mint_b.as_ref(),
                &pool.seed.to_le_bytes(),
                &[pool.bump],
            ];
            let signer = &[&seeds[..]];

            token::transfer(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.vault_a.to_account_info(),
                        to: ctx.accounts.user_a.to_account_info(),
                        authority: ctx.accounts.pool.to_account_info(),
                    },
                    signer,
                ),
                amount_out,
            )?;
        }

        msg!("Swap success! Input: {}, Output: {}", amount_in, amount_out);
        Ok(())
    }
}

// --- 数据结构 ---

#[account]
pub struct Pool {
    pub authority: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub seed: u64, // 用于区分不同池子的种子
    pub bump: u8,
}

// --- Context ---

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        // 种子：pool + mint_a + mint_b + seed
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump,
        space = 8 + 32 + 32 + 32 + 8 + 1
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        init,
        payer = authority,
        associated_token::mint = mint_a,
        associated_token::authority = pool, // Vault 归 PDA 管
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = authority,
        associated_token::mint = mint_b,
        associated_token::authority = pool,
    )]
    pub vault_b: Account<'info, TokenAccount>,

    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        associated_token::mint = pool.mint_a,
        associated_token::authority = pool,
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = pool.mint_b,
        associated_token::authority = pool,
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut)]
    pub provider_a: Account<'info, TokenAccount>, // 用户的 A
    #[account(mut)]
    pub provider_b: Account<'info, TokenAccount>, // 用户的 B

    #[account(mut)]
    pub provider: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        associated_token::mint = pool.mint_a,
        associated_token::authority = pool,
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = pool.mint_b,
        associated_token::authority = pool,
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user_a: Account<'info, TokenAccount>, // 用户收/付 A
    #[account(mut)]
    pub user_b: Account<'info, TokenAccount>, // 用户收/付 B

    #[account(mut)]
    pub user: Signer<'info>,

    pub token_program: Program<'info, Token>,
}
