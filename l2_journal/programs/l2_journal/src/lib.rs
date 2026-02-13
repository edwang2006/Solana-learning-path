use anchor_lang::prelude::*;

declare_id!("CNRyPQRFQmrpbCiCUCEQyHQL384ijg7USbWb5kcNg5u4"); // 记得替换成你的 program id

#[program]
pub mod l2_journal {
    use super::*;

    // 1. 创建日记条目
    pub fn create_entry(ctx: Context<CreateEntry>, title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.owner = *ctx.accounts.owner.key;
        journal_entry.title = title;
        journal_entry.message = message;
        Ok(())
    }

    // 2. 更新日记条目
    pub fn update_entry(ctx: Context<UpdateEntry>, _title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.message = message;
        Ok(())
    }
}

#[account]
pub struct JournalEntry {
    pub owner: Pubkey,    // 谁写的
    pub title: String,    // 标题
    pub message: String,  // 内容
}

#[derive(Accounts)]
#[instruction(title: String)] // 告诉 Anchor 这里有一个指令参数叫 title
pub struct CreateEntry<'info> {
    #[account(
        init, 
        // --- PDA 核心魔法 ---
        // 种子：常量字符串 "journal" + 用户公钥 + 标题
        seeds = [b"journal", owner.key().as_ref(), title.as_bytes()], 
        bump, // 自动计算 bump 值（碰撞值）
        payer = owner, 
        // 空间计算：8(discriminator) + 32(pubkey) + 4+50(title) + 4+200(message)
        // 这里为了简单，我们预估一个足够大的空间
        space = 8 + 32 + 4 + 50 + 4 + 200 
    )]
    pub journal_entry: Account<'info, JournalEntry>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct UpdateEntry<'info> {
    #[account(
        mut,
        // 这里不需要 init，只需要根据同样的种子找到地址
        seeds = [b"journal", owner.key().as_ref(), title.as_bytes()], 
        bump,
        // 增加一个约束：只有 owner 才能修改！
        realloc = 8 + 32 + 4 + 50 + 4 + 200, // 如果内容变长，可能需要重新分配空间(这里保持不变)
        realloc::payer = owner, 
        realloc::zero = true, 
    )]
    pub journal_entry: Account<'info, JournalEntry>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}
