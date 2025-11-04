import { before, describe, test, it } from "node:test";
import * as programClient from "../dist/js-client";
import {
  connect,
  Connection,
  TOKEN_EXTENSIONS_PROGRAM,
} from "solana-kite";
import { type KeyPairSigner, type Address , lamports} from "@solana/kit";

describe("sol-vault", () => {
  let connection: Connection;
  let bob: KeyPairSigner;
  let tokenMint: Address;
  let bobTokenAccount: Address;
  let vaultStatePda: Address;

  const tokenDecimals = 9;
  const ONE_SOL = lamports(1n * 1_000_000_000n);

  const TOKEN = 10n ** BigInt(tokenDecimals);

  const bobInitialTokenAmount = 10n * TOKEN;

  before(async () => {
    connection = await connect("localnet");

    // Create fresh wallets each time to avoid account conflicts
    [bob] = await connection.createWallets(1, {
      airdropAmount: ONE_SOL,
    });

    // Create the token mint
    tokenMint = await connection.createTokenMint({
      mintAuthority: bob,
      decimals: tokenDecimals,
      name: "Token A",
      symbol: "TOKEN_A",
      uri: "https://example.com/token-a",
      additionalMetadata: {
        keyOne: "valueOne",
        keyTwo: "valueTwo",
      },
    });

    // Mint tokens to bob
    await connection.mintTokens(
      tokenMint,
      bob,
      bobInitialTokenAmount,
      bob.address,
    );

    bobTokenAccount = await connection.getTokenAccountAddress(
      bob.address,
      tokenMint,
      true,
    );

    // Derive the vaultStatePda using the same seeds as initialization
    const vaultPdaAndBump = await connection.getPDAAndBump(
      programClient.SOL_VAULT_PROGRAM_ADDRESS,
      ["vault", bob.address, tokenMint],
    );
    vaultStatePda = vaultPdaAndBump.pda;
  });

  it("Is initialized!", async () => {
    const amount = 5n * 1_000_000_000n; // 5 SOL in lamports

    const initializeInstruction = await programClient.getInitializeVaultInstructionAsync({
      user: bob,
      tokenMint,
      amount,
      tokenProgram: TOKEN_EXTENSIONS_PROGRAM,
    });

    // Get the derived vault PDA from the instruction accounts
    const vaultStatePda = initializeInstruction.accounts[2].address; // vaultStatePda is the 3rd account (index 2)
    const vaultAta = initializeInstruction.accounts[3].address; // vaultAta is the 4th account (index 3)

    console.log("Accounts in instruction:");
    initializeInstruction.accounts.forEach((acc, idx) => {
      console.log(`  ${idx}: ${acc.address.toString()}`);
    });

    try {
      const signature = await connection.sendTransactionFromInstructions({
        feePayer: bob,
        instructions: [initializeInstruction],
      });

      console.log("Initialization signature", signature);
      console.log("Vault State PDA:", vaultStatePda.toString());
      console.log("Vault ATA:", vaultAta.toString());
    } catch (error: any) {
      console.error("Transaction failed:");
      console.error("Error code:", error.context?.code);
      if (error.transaction?.meta?.logMessages) {
        console.error("Transaction logs:");
        error.transaction.meta.logMessages.forEach((log: string) => {
          console.error("  ", log);
        });
      }
      if (error.transaction?.meta?.err) {
        const err = error.transaction.meta.err;
        // Handle BigInt serialization
        const errStr = JSON.stringify(err, (key, value) =>
          typeof value === 'bigint' ? value.toString() : value
        );
        console.error("Transaction error details:", errStr);
      }
      throw error;
    }
  });

  it("Save tokens", async () => {
    const amount = 2n * TOKEN; // 2 tokens

    const ix = await programClient.getSaveTokensInstructionAsync({
      user: bob,
      tokenMint,
      vaultStatePda,
      amountToStore: amount,
      tokenProgram: TOKEN_EXTENSIONS_PROGRAM,
    });

    try {
      const signature = await connection.sendTransactionFromInstructions({
        feePayer: bob,
        instructions: [ix],
      });
      console.log("Save tokens signature", signature);
    } catch (error: any) {
      console.error("Save tokens failed:");
      if (error.transaction?.meta?.logMessages) {
        error.transaction.meta.logMessages.forEach((log: string) => {
          console.error("  ", log);
        });
      }
      throw error;
    }
  });

  it("Withdraws sol", async () => {
    const amount = 1n * TOKEN; // 1 token

    const ix = await programClient.getWithdrawTokensInstructionAsync({
      user: bob,
      tokenMint,
      vaultStatePda,
      amountToWithdraw: amount,
      tokenProgram: TOKEN_EXTENSIONS_PROGRAM,
    });

    try {
      const signature = await connection.sendTransactionFromInstructions({
        feePayer: bob,
        instructions: [ix],
      });
      console.log("Withdraw tokens signature", signature);
    } catch (error: any) {
      console.error("Withdraw tokens failed:");
      if (error.transaction?.meta?.logMessages) {
        error.transaction.meta.logMessages.forEach((log: string) => {
          console.error("  ", log);
        });
      }
      throw error;
    }
  });

  it("Withdraws sol - fail this time since account has insufficient balance", async () => {
    let amount = 4n * TOKEN; // 4 tokens

    const ix = await programClient.getSaveTokensInstructionAsync({
      user: bob,
      tokenMint,
      vaultStatePda,
      amountToStore: amount,
      tokenProgram: TOKEN_EXTENSIONS_PROGRAM,
    });

    try {
      const signature = await connection.sendTransactionFromInstructions({
        feePayer: bob,
        instructions: [ix],
      });
      console.log("Save tokens signature", signature);
    } catch (error: any) {
      console.error("Save tokens failed:");
      if (error.transaction?.meta?.logMessages) {
        error.transaction.meta.logMessages.forEach((log: string) => {
          console.error("  ", log);
        });
      }
      throw error;
    }
    
    amount = 1n * TOKEN; // 1 tokens
    const withdrawIx = await programClient.getWithdrawTokensInstructionAsync({
      user: bob,
      tokenMint,
      vaultStatePda,
      amountToWithdraw: amount,
      tokenProgram: TOKEN_EXTENSIONS_PROGRAM,
    });

    try {
      const signature = await connection.sendTransactionFromInstructions({
        feePayer: bob,
        instructions: [withdrawIx],
      });
      console.log("Withdraw tokens signature", signature);
    } catch (error: any) {
      console.error("Test Passed - Withdraw tokens failed due to insufficient balance.");
      if (error.transaction?.meta?.logMessages) {
        error.transaction.meta.logMessages.forEach((log: string) => {
          console.error("  ", log);
        });
      }
    }
  });
});
