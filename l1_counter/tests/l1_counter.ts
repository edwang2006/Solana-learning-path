import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { L1Counter } from "../target/types/l1_counter";
import { assert } from "chai";

describe("l1_counter", () => {
  // 配置本地环境
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.L1Counter as Program<L1Counter>;
  
  // 生成一个新密钥对作为计数器账户
  const counterAccount = anchor.web3.Keypair.generate();

  it("Is initialized!", async () => {
    // 调用 initialize 指令
    await program.methods
      .initialize()
      .accounts({
        counter: counterAccount.publicKey,
        user: provider.wallet.publicKey,
      })
      .signers([counterAccount]) // 因为这是新账户，需要它自己的签名来创建
      .rpc();

    // 抓取链上数据验证
    const account = await program.account.counter.fetch(counterAccount.publicKey);
    console.log("Count is:", account.count.toString());
    assert.ok(account.count.eq(new anchor.BN(0)));
  });

  it("Increments", async () => {
    // 调用 increment 指令
    await program.methods
      .increment()
      .accounts({
        counter: counterAccount.publicKey,
      })
      .rpc();

    const account = await program.account.counter.fetch(counterAccount.publicKey);
    console.log("Count is:", account.count.toString());
    assert.ok(account.count.eq(new anchor.BN(1)));
  });
});
