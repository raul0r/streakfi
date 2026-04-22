import BN from "bn.js";
import assert from "assert";
import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import * as anchor from "@coral-xyz/anchor";
import * as assert from "assert";
import type { Streakfi } from "../target/types/streakfi";

describe("StreakFi Tests", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.Streakfi as anchor.Program<Streakfi>;
  
  const program = program;
  const wallet = pg.wallet;
  const globalState = anchor.web3.Keypair.generate();

  it("1. Initializes the Protocol", async () => {
    const tx = await program.methods
      .initializeProtocol()
      .accounts({
        globalState: globalState.publicKey,
        admin: wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([globalState])
      .rpc();

    console.log("✅ Protocol initialized! Transaction Signature:", tx);

    const stateData = await program.account.globalState.fetch(globalState.publicKey);
    assert.ok(stateData.admin.equals(wallet.publicKey), "Admin should be our wallet");
    assert.equal(stateData.totalActiveSavers.toString(), "0", "Should start with 0 savers");
  });

  it("2. Starts a 6-Month Savings Plan", async () => {
    const [userSavingsPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("savings_account"), wallet.publicKey.toBuffer()],
      program.programId
    );

    const monthlyAmount = new anchor.BN(2 * anchor.web3.LAMPORTS_PER_SOL); 
    const monthsToLock = 6;

    const tx = await program.methods
      .startSavingsPlan(monthlyAmount, monthsToLock)
      .accounts({
        globalState: globalState.publicKey,
        userSavingsAccount: userSavingsPda,
        user: wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    console.log("✅ Savings Plan Created! Transaction Signature:", tx);

    const accountData = await program.account.userSavingsAccount.fetch(userSavingsPda);
    
    console.log(`🔒 Locked for: ${accountData.lockDurationMonths} months`);
    console.log(`💰 Monthly Goal: ${accountData.monthlyCommitment.toString()} lamports`);
    
    assert.equal(accountData.lockDurationMonths, 6);
    assert.equal(accountData.isActive, true);
  });
});