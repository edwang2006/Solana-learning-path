import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { L2Journal } from "../target/types/l2_journal";
import { assert } from "chai";

describe("l2_journal", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.L2Journal as Program<L2Journal>;
  const me = provider.wallet;

  it("Creates a journal entry", async () => {
    const title = "My First Day";
    const message = "Hello Solana World!";

    // 1. 在客户端计算 PDA 地址
    // findProgramAddressSync 对应 Rust 里的 seeds
    const [journalEntryAddress] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("journal"),    // 种子1
        me.publicKey.toBuffer(),   // 种子2
        Buffer.from(title),        // 种子3
      ],
      program.programId
    );

    // 2. 调用指令
    await program.methods
      .createEntry(title, message)
      .accounts({
        journalEntry: journalEntryAddress, // 传入算出来的地址
        owner: me.publicKey,
      })
      .rpc();

    // 3. 验证数据
    const account = await program.account.journalEntry.fetch(journalEntryAddress);
    console.log("On-chain Title:", account.title);
    console.log("On-chain Message:", account.message);

    assert.equal(account.title, title);
    assert.equal(account.message, message);
  });

  it("Updates a journal entry", async () => {
    const title = "My First Day"; // 必须用同样的标题才能找到同一个账户
    const newMessage = "Updated: Solana is awesome!";

    // 再次计算地址 (虽然在这个作用域里其实可以用上面的变量，但为了演示再算一次)
    const [journalEntryAddress] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("journal"), me.publicKey.toBuffer(), Buffer.from(title)],
      program.programId
    );

    await program.methods
      .updateEntry(title, newMessage)
      .accounts({
        journalEntry: journalEntryAddress,
        owner: me.publicKey,
      })
      .rpc();

    const account = await program.account.journalEntry.fetch(journalEntryAddress);
    console.log("Updated Message:", account.message);
    assert.equal(account.message, newMessage);
  });
});
