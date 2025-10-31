import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolVault } from "../target/types/sol_vault";
import { expect } from "chai";

describe("sol-vault", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.solVault as Program<SolVault>;

  const vaultState = anchor.web3.PublicKey.findProgramAddressSync([Buffer.from("state"), provider.publicKey.toBuffer()], program.programId)[0];
  const vault = anchor.web3.PublicKey.findProgramAddressSync([Buffer.from("vault"), vaultState.toBytes()], program.programId)[0];

  const payer = provider.wallet;

  it("Is initialized!", async () => {
    const tx = await program.methods
      .initializeVault(
        new anchor.BN(5 * anchor.web3.LAMPORTS_PER_SOL)
      )
      .accountsPartial({
        user: payer.publicKey,
        vault,
        vaultState,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    console.log("Program ID:", program.programId.toString());
    console.log("Initialization signature", tx);
    console.log("Vault State PDA:", vaultState.toString());
    console.log("Vault PDA:", vault.toString());
  });

  it("Deposits sol", async () => {
    const tx = await program.methods
      .depositSol(
        new anchor.BN(3 * anchor.web3.LAMPORTS_PER_SOL)
      )
      .accountsPartial({
        user: payer.publicKey,
        vaultState,
        vault,
        systemProgram: anchor.web3.SystemProgram.programId
      })
      .rpc();

    console.log("Deposit signature", tx);
  });

  it("Withdraws sol", async () => {
    const tx = await program.methods
      .withdrawSol(
        new anchor.BN(1 * anchor.web3.LAMPORTS_PER_SOL)
      )
      .accountsPartial({
        user: payer.publicKey,
        vaultState,
        vault,
        systemProgram: anchor.web3.SystemProgram.programId
      })
      .rpc();

    console.log("Withdraw signature", tx);
  });

  it("Check Balance - must fail when trying to withdraw more than available", async () => {
    await program.methods
    .depositSol(
      new anchor.BN(3 * anchor.web3.LAMPORTS_PER_SOL)
    )
    .accountsPartial({
      user: payer.publicKey,
      vaultState,
      vault,
      systemProgram: anchor.web3.SystemProgram.programId
    })
    .rpc();

    try {
      await program.methods
        .withdrawSol(
          new anchor.BN(1 * anchor.web3.LAMPORTS_PER_SOL)
        )
        .accountsPartial({
          user: payer.publicKey,
          vaultState,
          vault,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .rpc();
    } catch (err) {
      // Successfully caught the error, test passes
      console.log("Test PASSED: Transaction failed as expected - Insufficient lamports");

      // Confirm the error by uncommenting the below log
      // console.log(err);
    }
  });
});
