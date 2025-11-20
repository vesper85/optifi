import * as anchor from "@coral-xyz/anchor";
import { Keypair, Connection, PublicKey } from "@solana/web3.js";
import {
  createMint,
  mintTo,
  getAssociatedTokenAddress,
  createAssociatedTokenAccount,
} from "@solana/spl-token";
import fs from "fs";
import dotenv from "dotenv";

dotenv.config();

async function main() {
  // 1. Setup
  const connection = new Connection("http://127.0.0.1:8899", "confirmed");

  const payer = anchor.AnchorProvider.env();

  // Load the Payer (Your Wallet) from the default Anchor config or .env
  // For simplicity here, assuming you have a keypair file or use the provider wallet
  const walletKey = JSON.parse(
    fs.readFileSync(process.env.ANCHOR_WALLET!).toString()
  );

  // 2. Create the Mint (Deterministic or Random)
  // We'll use a new random Keypair for the Mint so we have its private key if needed (for minting more later)
  const mintKeypair = Keypair.generate();

  console.log("🍬 Creating Mock USDC Mint...");
  const mint = await createMint(
    connection,
    payer,
    payer.publicKey, // Mint Authority (You)
    null, // Freeze Authority
    6, // Decimals (Same as USDC)
    mintKeypair
  );

  console.log(`✅ Mint Created: ${mint.toBase58()}`);

  // 3. Save to .env (Append or Log)
  console.log("\n⚠️  ACTION REQUIRED: Add this to your .env file:");
  console.log(`MOCK_USDC_MINT=${mint.toBase58()}`);

  // Optional: Save the mint keypair to a file if you want to mint more later
  fs.writeFileSync(
    "mock-usdc-keypair.json",
    JSON.stringify(Array.from(mintKeypair.secretKey))
  );
  console.log("Saved mint keypair to mock-usdc-keypair.json");

  // 4. Pre-fund the AI Agent (so it's ready to work)
  if (process.env.AI_WALLET_PUBLIC_KEY) {
    const aiPubkey = new PublicKey(process.env.AI_WALLET_PUBLIC_KEY);
    const aiAta = await createAssociatedTokenAccount(
      connection,
      payer,
      mint,
      aiPubkey
    );
    await mintTo(connection, payer, mint, aiAta, payer, 100_000_000_000); // 100k USDC
    console.log("💰 Funded AI Agent with 100k Mock USDC");
  }
}

main();
