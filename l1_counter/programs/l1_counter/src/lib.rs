use anchor_lang::prelude::*;

declare_id!("wLsGSnPCSxetYf4GJ7eSyGk9YEZWLpcpWrPpqALQVdA"); // 后面部署时需替换

#[program]
pub mod l1_counter {
    use super::*;

    // 指令 1: 初始化计数器
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = 0; // 初始值为 0
        msg!("Counter Initialized!"); // 链上日志
        Ok(())
    }

    // 指令 2: 计数加一
    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count += 1;
        msg!("Current count is: {}", counter.count);
        Ok(())
    }
}

// --- 数据结构 (Account) ---
#[account]
pub struct Counter {
    pub count: u64, // 存储一个 64位无符号整数 (8 字节)
}

// --- 上下文验证 (Context) ---

// 验证 Initialize 指令的上下文
#[derive(Accounts)]
pub struct Initialize<'info> {
    // 1. init: 告诉 Anchor 这是一个新账户，需要初始化
    // 2. payer = user: 谁付租金？用户付
    // 3. space = 8 + 8: 
    //    前 8 字节是 Anchor 的 Discriminator (必需)
    //    后 8 字节是 count (u64) 的大小
    #[account(init, payer = user, space = 8 + 8)]
    pub counter: Account<'info, Counter>,
    
    #[account(mut)]
    pub user: Signer<'info>, // 签名者，也是付钱的人
    
    pub system_program: Program<'info, System>, // 创建账户必需的系统程序
}

// 验证 Increment 指令的上下文
#[derive(Accounts)]
pub struct Increment<'info> {
    // 这里不需要 init，只需要 mut (可变)，因为我们要修改里面的值
    #[account(mut)]
    pub counter: Account<'info, Counter>, 
}
