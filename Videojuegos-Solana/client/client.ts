import * as anchor from "@coral-xyz/anchor";

const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

const program = anchor.workspace.Gaming;

async function main() {

  const videojuego = anchor.web3.Keypair.generate();

  console.log("Cuenta videojuego:", videojuego.publicKey.toString());

  // CREATE
  await program.methods
    .crearVideojuego("The Legend of Zelda", "Aventura", new anchor.BN(1200))
    .accounts({
      videojuego: videojuego.publicKey,
      usuario: provider.wallet.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([videojuego])
    .rpc();

  console.log("Videojuego creado");

  // UPDATE
  await program.methods
    .actualizarVideojuego("The Legend of Zelda: TOTK", "Aventura", new anchor.BN(1500))
    .accounts({
      videojuego: videojuego.publicKey,
      usuario: provider.wallet.publicKey,
    })
    .rpc();

  console.log("Videojuego actualizado");

  // DELETE
  await program.methods
    .eliminarVideojuego()
    .accounts({
      videojuego: videojuego.publicKey,
      usuario: provider.wallet.publicKey,
    })
    .rpc();

  console.log("Videojuego eliminado");

}

main();
