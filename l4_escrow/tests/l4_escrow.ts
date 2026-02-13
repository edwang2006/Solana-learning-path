import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { L4Escrow } from "../target/types/l4_escrow";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAssociatedTokenAddress,
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID
} from "@solana/spl-token";
import { assert } from "chai";

describe("l4_escrow", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.L4Escrow as Program<L4Escrow>;

  // --- 关键修改：显式获取 Payer ---
  // 强制把 wallet 转成 NodeWallet 类型，才能拿到 payer (Keypair)
  const wallet = provider.wallet as anchor.Wallet; 
  const payer = wallet.payer; 
  
  const maker = provider.wallet; 
  const taker = anchor.web3.Keypair.generate();

  let mintA: anchor.web3.PublicKey;
  let mintB: anchor.web3.PublicKey;
  
  let makerTokenAccountA: anchor.web3.PublicKey;
  let makerTokenAccountB: anchor.web3.PublicKey;
  let takerTokenAccountA: anchor.web3.PublicKey;
  let takerTokenAccountB: anchor.web3.PublicKey;
  
  let offerAddress: anchor.web3.PublicKey;
  let vaultAddress: anchor.web3.PublicKey;

  const offerId = new anchor.BN(1);
  const tokenAAmount = new anchor.BN(100);
  const tokenBAmount = new anchor.BN(50);

  it("Setup Mints and Token Accounts", async () => {
    // 1. 给 Bob 转 SOL (用 payer 付钱)
    await provider.connection.requestAirdrop(taker.publicKey, 10 * anchor.web3.LAMPORTS_PER_SOL);

    // 2. 创建 Mint (注意这里用 payer)
    mintA = await createMint(provider.connection, payer, maker.publicKey, null, 6);
    mintB = await createMint(provider.connection, payer, maker.publicKey, null, 6);

    // 3. 创建 ATA (用 payer 付租金)
    makerTokenAccountA = (await getOrCreateAssociatedTokenAccount(provider.connection, payer, mintA, maker.publicKey)).address;
    makerTokenAccountB = (await getOrCreateAssociatedTokenAccount(provider.connection, payer, mintB, maker.publicKey)).address;
    
    takerTokenAccountA = (await getOrCreateAssociatedTokenAccount(provider.connection, payer, mintA, taker.publicKey)).address;
    takerTokenAccountB = (await getOrCreateAssociatedTokenAccount(provider.connection, payer, mintB, taker.publicKey)).address;

    // 4. 发币 (用 payer 签名)
    await mintTo(provider.connection, payer, mintA, makerTokenAccountA, maker.publicKey, 1000);
    await mintTo(provider.connection, payer, mintB, takerTokenAccountB, maker.publicKey, 1000);

    console.log("Setup complete!");
  });

  // ... 后面的 makeOffer 和 takeOffer 测试保持不变 ...
  it("Make Offer (Alice deposits Token A)", async () => {
    // 重新计算地址，防止变量丢失
    [offerAddress] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("offer"), maker.publicKey.toBuffer(), offerId.toArrayLike(Buffer, "le", 8)],
      program.programId
    );
    vaultAddress = await getAssociatedTokenAddress(mintA, offerAddress, true);

    await program.methods
      .makeOffer(offerId, tokenAAmount, tokenBAmount)
      .accounts({
        offer: offerAddress,
        vault: vaultAddress,
        maker: maker.publicKey,
        tokenMintA: mintA,
        tokenMintB: mintB,
        makerTokenAccountA: makerTokenAccountA,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .rpc(); // provider 自动签名
      
     console.log("Offer created!");
  });

  it("Take Offer (Bob pays Token B, gets Token A)", async () => {
    await program.methods
      .takeOffer()
      .accounts({
        taker: taker.publicKey,
        maker: maker.publicKey,
        tokenMintA: mintA,
        tokenMintB: mintB,
        offer: offerAddress,
        vault: vaultAddress,
        makerTokenAccountB: makerTokenAccountB,
        takerTokenAccountA: takerTokenAccountA,
        takerTokenAccountB: takerTokenAccountB,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .signers([taker]) 
      .rpc();
      
    console.log("Trade successful!");
  });
});
