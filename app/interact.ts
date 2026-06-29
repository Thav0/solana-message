/**
 * Interage com o programa `message` na devnet.
 * Deriva o PDA da mensagem (seed = "message" + authority), chama `initialize`
 * (se ainda nao existir) e em seguida `set_message`, imprimindo as assinaturas.
 *
 * Uso:
 *   ANCHOR_PROVIDER_URL=https://api.devnet.solana.com \
 *   ANCHOR_WALLET=/Users/gusthvo/Downloads/solana/challenge1/devnet-wallet.json \
 *   yarn ts-node app/interact.ts
 */
import * as anchor from "@coral-xyz/anchor";
import idl from "../target/idl/message.json";

async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = new anchor.Program(idl as anchor.Idl, provider);
  const authority = provider.wallet.publicKey;

  const [messagePda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("message"), authority.toBuffer()],
    program.programId
  );

  console.log("Program ID :", program.programId.toBase58());
  console.log("Message PDA:", messagePda.toBase58());
  console.log("Authority  :", authority.toBase58());

  const existing = await provider.connection.getAccountInfo(messagePda);
  if (!existing) {
    const initSig = await program.methods
      .initialize()
      .accounts({
        payer: authority,
        message: messagePda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();
    console.log("initialize tx:", initSig);
  } else {
    console.log("message ja inicializada, pulando initialize");
  }

  const setSig = await program.methods
    .setMessage("gm devnet, Solana na Pratica!")
    .accounts({ message: messagePda, authority })
    .rpc();
  console.log("set_message tx:", setSig);

  const conta = await (program.account as any).message.fetch(messagePda);
  console.log("content final:", conta.content);
}

main().then(
  () => process.exit(0),
  (err) => {
    console.error(err);
    process.exit(1);
  }
);
