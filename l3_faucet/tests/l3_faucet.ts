import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { L3Faucet } from "../target/types/l3_faucet";
import { 
  getAssociatedTokenAddress, 
  createAssociatedTokenAccountInstruction, 
  getAccount 
} from "@solana/spl-token";
import { assert } from "chai";

describe("l3_faucet", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.L3Faucet as Program<L3Faucet>;
  const user = provider.wallet.publicKey;

  // 计算 Mint 的 PDA 地址
  const [mintPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("mint")],
    program.programId
  );

  it("Initializes the Mint", async () => {
    await program.methods
      .initialize()
      .accounts({
        mint: mintPda,
        user: user,
      })
      .rpc();
      
    console.log("Mint created at:", mintPda.toBase58());
  });

  it("Drips tokens", async () => {
    // 1. 获取用户在这个 Mint 下的 ATA 地址 (关联代币账户)
    const userTokenAccount = await getAssociatedTokenAddress(
      mintPda,
      user
    );

    // 2. 因为是测试环境，这个 ATA 可能还不存在，我们手动创建一个指令来创建它
    // 注意：在实际前端中，通常会检查是否存在，不存在则让用户创建
    const tx = new anchor.web3.Transaction();
    tx.add(
      createAssociatedTokenAccountInstruction(
        user,             // payer
        userTokenAccount, // ata address
        user,             // owner
        mintPda           // mint
      )
    );
    await provider.sendAndConfirm(tx); // 发送创建 ATA 的交易

    // 3. 调用 Drip 指令领水
    const amount = new anchor.BN(100_000_000); // 100个代币 (假设精度6)
    await program.methods
      .drip(amount)
      .accounts({
        mint: mintPda,
        tokenAccount: userTokenAccount,
      })
      .rpc();

    // 4. 验证余额
    const tokenAccountInfo = await getAccount(provider.connection, userTokenAccount);
    console.log("User Balance:", tokenAccountInfo.amount.toString());
    assert.equal(tokenAccountInfo.amount.toString(), "100000000");
  });
});
