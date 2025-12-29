import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MyProject } from "../target/types/my_project";
import { Keypair, SystemProgram } from "@solana/web3.js";
import { assert } from "chai";

describe("my-project", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();

  anchor.setProvider(provider);

  const program = anchor.workspace.myProject as Program<MyProject>;

  const [calciacc] = anchor.web3.PublicKey.findProgramAddressSync([
    Buffer.from("calci"), 
    provider.wallet.publicKey.toBuffer()
  ], program.programId)

  it("Is initialized calucator account !", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().accounts({
      feePayer: provider.wallet.publicKey,
    }).rpc();

    console.log("Your transaction signature", tx);

    const account = await program.account.calciResult.fetch(calciacc);

    assert.equal(account.calciResult, 0);
    
    assert.equal(account.payer.toBase58(), provider.wallet.publicKey.toBase58())
  });


    it("Is added !", async () => {
    // Add your test here.
    const tx = await program.methods.add(10, 12).accounts({
      calciAcc: calciacc,
    }).rpc();


    const account = await program.account.calciResult.fetch(calciacc);

    assert.equal(account.calciResult, 22);
    
  });

      it("Is failed when divied with zero", async () => {
    // Add your test here.

    try {
      const tx = await program.methods.div(10, 0).accounts({
        calciAcc: calciacc,
      }).rpc();
  
      assert.fail("expected division by zero failed");
      
    } catch (error) {
      const errMsg  = error.error.errorMessage;
      assert.equal(errMsg, "Division by zero is not allowed")
    }

    
  });

});
