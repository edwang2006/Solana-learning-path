import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { L5Amm } from "../target/types/l5_amm";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAssociatedTokenAddress,
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID
} from "@solana/spl-token";
import { assert } from "chai";

describe("l5_amm", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.L5Amm as Program<L5Amm>;

  // --- 关键修改：提取 Payer ---
  const wallet = provider.wallet as anchor.Wallet;
  const payer = wallet.payer; // 这是一个真实的 Keypair

  let mintA: anchor.web3.PublicKey;
  let mintB: anchor.web3.PublicKey;
  
  let userTokenA: anchor.web3.PublicKey;
  let userTokenB: anchor.web3.PublicKey;

  let poolPda: anchor.web3.PublicKey;
  let vaultA: anchor.web3.PublicKey;
  let vaultB: anchor.web3.PublicKey;

  const seed = new anchor.BN(12345);
  const initialLiquidityA = new anchor.BN(1000);
  const initialLiquidityB = new anchor.BN(1000);
  const swapAmountIn = new anchor.BN(100);

  it("Setup Environment (Mints & User ATAs)", async () => {
    // 1. 创建代币 (使用 payer)
    mintA = await createMint(provider.connection, payer, payer.publicKey, null, 6);
    mintB = await createMint(provider.connection, payer, payer.publicKey, null, 6);

    // 2. 创建用户 ATA (使用 payer)
    userTokenA = (await getOrCreateAssociatedTokenAccount(provider.connection, payer, mintA, payer.publicKey)).address;
    userTokenB = (await getOrCreateAssociatedTokenAccount(provider.connection, payer, mintB, payer.publicKey)).address;

    // 3. 印钞 (使用 payer)
    await mintTo(provider.connection, payer, mintA, userTokenA, payer.publicKey, 10000);
    await mintTo(provider.connection, payer, mintB, userTokenB, payer.publicKey, 10000);

    console.log("Environment Setup Complete!");
  });

  it("Initialize Pool", async () => {
    [poolPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("pool"),
        mintA.toBuffer(),
        mintB.toBuffer(),
        seed.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    vaultA = await getAssociatedTokenAddress(mintA, poolPda, true);
    vaultB = await getAssociatedTokenAddress(mintB, poolPda, true);

    await program.methods
      .initialize(seed)
      .accounts({
        pool: poolPda,
        vaultA: vaultA,
        vaultB: vaultB,
        mintA: mintA,
        mintB: mintB,
        authority: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .rpc();

    console.log("Pool Initialized!");
  });

  it("Deposit Liquidity", async () => {
    await program.methods
      .deposit(initialLiquidityA, initialLiquidityB)
      .accounts({
        pool: poolPda,
        vaultA: vaultA,
        vaultB: vaultB,
        providerA: userTokenA,
        providerB: userTokenB,
        provider: payer.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    // 验证
    const vaultABalance = await provider.connection.getTokenAccountBalance(vaultA);
    const vaultBBalance = await provider.connection.getTokenAccountBalance(vaultB);
    console.log(`Pool Depth: A=${vaultABalance.value.amount}, B=${vaultBBalance.value.amount}`);
    assert.equal(vaultABalance.value.amount, "1000");
  });

  it("Swap (Trade 100 A for B)", async () => {
    const userB_Before = await provider.connection.getTokenAccountBalance(userTokenB);

    await program.methods
      .swap(swapAmountIn, new anchor.BN(0)) // 0 = A->B
      .accounts({
        pool: poolPda,
        vaultA: vaultA,
        vaultB: vaultB,
        userA: userTokenA,
        userB: userTokenB,
        user: payer.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    const userB_After = await provider.connection.getTokenAccountBalance(userTokenB);
    const gainedB = Number(userB_After.value.amount) - Number(userB_Before.value.amount);
    
    console.log(`User swapped 100 A, got ${gainedB} B`);
    assert.equal(gainedB, 91); // 验证数学公式
  });
});
