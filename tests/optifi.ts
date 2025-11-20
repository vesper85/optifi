import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Optifi } from "../target/types/optifi";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import {
  createMint,
  createAssociatedTokenAccount,
  mintTo,
  getAssociatedTokenAddress,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

describe("optifi-test-token", () => {
  // 1. Setup Provider
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.Optifi as Program<Optifi>;
  const connection = provider.connection;

  // The Payer for all setup txs (the provider wallet)
  const payer = (provider.wallet as anchor.Wallet).payer;

  // --- VARIABLES ---
  let usdcMint: PublicKey; // The address of our "Mock USDC"
  let userUsdc: PublicKey; // Your wallet's token account
  let aiUsdc: PublicKey; // The AI Agent's token account

  let vaultPda: PublicKey;
  let vaultTreasury: PublicKey;

  // We'll use a separate Keypair for the AI Agent to make it realistic
  const aiAgent = Keypair.generate();

  console.log(aiAgent, "aiAgent");

  it("Setup: Create Mint & Fund Wallets", async () => {
    console.log("🔨 Creating Mock USDC Mint...");

    // 1. Create a new Mint (6 decimals like real USDC)
    usdcMint = await createMint(
      connection,
      payer, // Payer of the tx
      payer.publicKey, // Mint Authority (You)
      null, // Freeze Authority (None)
      6 // Decimals
    );
    console.log("   Mint Address:", usdcMint.toBase58());

    // 2. Create User's ATA and Mint 1,000 USDC
    userUsdc = await createAssociatedTokenAccount(
      connection,
      payer,
      usdcMint,
      payer.publicKey
    );
    await mintTo(
      connection,
      payer,
      usdcMint,
      userUsdc,
      payer,
      10000_000_000 // 10000 USDC (6 decimals)
    );
    console.log("   Minted 1,000 Mock USDC to User");

    // 3. Create AI Agent's ATA and Mint 1,000 USDC
    // (First, fund AI with some SOL for fees)
    await connection.requestAirdrop(aiAgent.publicKey, 1000000000); // 1 SOL

    aiUsdc = await createAssociatedTokenAccount(
      connection,
      payer,
      usdcMint,
      aiAgent.publicKey
    );
    await mintTo(
      connection,
      payer,
      usdcMint,
      aiUsdc,
      payer,
      10000_000_000 // 10000 USDC
    );
    console.log("   Minted 1,000 Mock USDC to AI Agent");

    // 4. Derive Vault PDAs using our NEW Mint
    [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), usdcMint.toBuffer()],
      program.programId
    );
    vaultTreasury = await getAssociatedTokenAddress(usdcMint, vaultPda, true);
  });

  it("1. Initialize Vault", async () => {
    await program.methods
      .initializeVault(
        aiAgent.publicKey, // Set the separate AI Keypair as authority
        new anchor.BN(50) // 0.5% Fee
      )
      .accounts({
        tokenMint: usdcMint, // Use our Mock Mint
        // Vault & Treasury resolved automatically by seeds
      } as any)
      .rpc();
    console.log("✅ Vault Initialized");
  });

  it("2. User Deposits 100 USDC", async () => {
    const amount = new anchor.BN(100_000_000); // 100 USDC

    await program.methods
      .deposit(amount)
      .accounts({
        user: provider.publicKey,
        userTokenAccount: userUsdc,
        vault: vaultPda,
        treasury: vaultTreasury,
        tokenMint: usdcMint,
      } as any)
      .rpc();

    console.log("✅ User Deposited 100 USDC");
  });

  it("3. AI Executes Rebalance (Injects Yield)", async () => {
    const profit = new anchor.BN(10_000_000); // 10 USDC Profit

    await program.methods
      .rebalance(profit)
      .accounts({
        aiAgent: aiAgent.publicKey, // Sign as the AI Keypair
        vault: vaultPda,
        treasury: vaultTreasury,
        aiTokenAccount: aiUsdc, // AI pays from their wallet
        tokenProgram: TOKEN_PROGRAM_ID,
      } as any)
      .signers([aiAgent]) // <--- The AI must sign this tx
      .rpc();

    console.log("✅ AI Injected 10 USDC Yield");
  });

  it("4. Verify Share Price Increase", async () => {
    const vaultAccount = await program.account.vault.fetch(vaultPda);
    const totalAssets = vaultAccount.totalAssets.toNumber();
    const totalShares = vaultAccount.totalShares.toNumber();

    console.log(
      `📊 Stats -> Assets: ${totalAssets / 1e6} | Shares: ${totalShares / 1e6}`
    );

    const sharePrice = totalAssets / totalShares;
    console.log(`📈 Share Price: ${sharePrice.toFixed(4)}`);

    if (sharePrice > 1.0) {
      console.log("✅ SUCCESS: Share Price increased!");
    } else {
      throw new Error("FAILURE: Share Price did not increase");
    }
  });
});
