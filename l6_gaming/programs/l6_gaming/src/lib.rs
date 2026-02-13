use anchor_lang::prelude::*;
use anchor_lang::solana_program::system_instruction;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS"); // ⚠️ 记得把这里换成你终端里 anchor keys sync 之后显示的那个 ID

#[program]
pub mod l6_gaming {
    use super::*;

    pub fn setup_game(ctx: Context<SetupGame>, amount: u64) -> Result<()> {
        let ix = system_instruction::transfer(
            &ctx.accounts.admin.key(),
            &ctx.accounts.game_vault.key(),
            amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.admin.to_account_info(),
                ctx.accounts.game_vault.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;
        msg!("Game setup! Vault balance: {}", amount);
        Ok(())
    }

    pub fn play_game(ctx: Context<PlayGame>, bet_amount: u64) -> Result<()> {
        let player = &ctx.accounts.player;
        let game_vault = &mut ctx.accounts.game_vault;

        // 1. 收钱
        let ix = system_instruction::transfer(
            &player.key(),
            &game_vault.key(),
            bet_amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                player.to_account_info(),
                game_vault.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        // 2. 猜硬币 (伪随机)
        let clock = Clock::get()?;
        let random_seed = clock.unix_timestamp;
        let is_winner = random_seed % 2 == 0; 

        if is_winner {
            // 3. 赔钱 (2倍)
            let payout = bet_amount * 2;
            msg!("Winner! Paying out {} lamports", payout);
            **game_vault.try_borrow_mut_lamports()? -= payout;
            **player.try_borrow_mut_lamports()? += payout;
        } else {
            msg!("Loser!");
        }

        Ok(())
    }
}

#[derive(Accounts)]
pub struct SetupGame<'info> {
    #[account(
        init,  // <--- 关键修改：这里原来是 init_if_needed，现在改成 init
        seeds = [b"vault"], 
        bump,
        payer = admin,
        space = 8
    )]
    pub game_vault: SystemAccount<'info>, 

    #[account(mut)]
    pub admin: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PlayGame<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut, 
        seeds = [b"vault"], 
        bump
    )]
    pub game_vault: SystemAccount<'info>, 
    
    pub system_program: Program<'info, System>,
}
