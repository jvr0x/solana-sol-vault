import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { SolVault } from "../target/types/sol_vault";
import { assert } from "chai";

describe("sol_vault", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  
  const user = provider.wallet.publicKey;
  const program = anchor.workspace.solVault as Program<SolVault>;

  it('Deposit', async () => {
    const tx = await program.methods.deposit(new BN(1000000000))
      .accounts({
        signer: user,
      })
      .rpc();
    
    console.log("Deposit transaction signature:", tx);
    
  });
  
  it('Deposit should fail as the vault already exists', async () => {
      // Vault already exists from previous test
      try {
        await program.methods.deposit(new BN(1000000000))
          .accounts({
            signer: user,
          })
          .rpc();
  
        assert.fail("Expected VaultAlreadyExists error");
      } catch (error) {
        // Check the error message contains your custom error
        const errorMsg = error.toString();
        assert.ok(
          errorMsg.includes("VaultAlreadyExists"),
          `Expected VaultAlreadyExists error, got: ${errorMsg}`
        );
      }
    });
  
  it('Withdraw from vault', async () => { 
    const tx = await program.methods.withdraw()
      .accounts({
        signer: user,
      })
      .rpc();
    
    console.log("Withdraw transaction signature:", tx);

  })
  
});
