use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message as SolMessage, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_initialize_and_set_message() {
    let program_id = message::id();
    let payer = Keypair::new();
    let message_pda = Pubkey::find_program_address(
        &[message::constants::MESSAGE_SEED, payer.pubkey().as_ref()],
        &program_id,
    )
    .0;

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/message.so"
    ));
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    // initialize
    let instruction = Instruction::new_with_bytes(
        program_id,
        &message::instruction::Initialize {}.data(),
        message::accounts::Initialize {
            payer: payer.pubkey(),
            message: message_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = SolMessage::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();
    assert!(svm.send_transaction(tx).is_ok());

    let account = svm.get_account(&message_pda).unwrap();
    let mut data: &[u8] = &account.data;
    let state = message::state::Message::try_deserialize(&mut data).unwrap();
    assert_eq!(state.authority, payer.pubkey());
    assert_eq!(state.content, "");

    // set_message (state mutation)
    let instruction = Instruction::new_with_bytes(
        program_id,
        &message::instruction::SetMessage {
            content: "gm solana".to_string(),
        }
        .data(),
        message::accounts::SetMessage {
            message: message_pda,
            authority: payer.pubkey(),
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = SolMessage::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();
    assert!(svm.send_transaction(tx).is_ok());

    let account = svm.get_account(&message_pda).unwrap();
    let mut data: &[u8] = &account.data;
    let state = message::state::Message::try_deserialize(&mut data).unwrap();
    assert_eq!(state.content, "gm solana");
}
