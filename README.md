# message — Solana na Prática (Workshop 3)

Programa Anchor de **registro de mensagem** na **devnet**. Cada usuário tem uma
conta de mensagem própria (PDA derivado da seed `"message" + authority`). A
instrução `initialize` cria a conta com conteúdo vazio; `set_message` muta o
estado, gravando um texto (até 200 bytes) — só a `authority` pode atualizar.

## Program ID (devnet)

```
99ov6ZRYrY3c7Bcsogd2WYjwygaF2cDikg6Hw26DxvL4
```

## Links Solana Explorer (devnet)

- **Programa:**
  https://explorer.solana.com/address/99ov6ZRYrY3c7Bcsogd2WYjwygaF2cDikg6Hw26DxvL4?cluster=devnet
- **Transação `initialize`:**
  https://explorer.solana.com/tx/2vL87LEebsCC7sXrG1ESMpLi8gLDHzE1RDoGDL9RNqQJMVqZwu3gjem6NCzNnLofZuPM3qtvwVW6u9dgypNEiu8G?cluster=devnet
- **Transação `set_message` (mutação de estado):**
  https://explorer.solana.com/tx/3bdy4XXzgEki5cTQELPGLTa5eXjW8iVaL9SBDVTSUXRZDPvtouynRuVRcFf5eAsE1aRdv99kKWo1cc1g3ELZ7Nuw?cluster=devnet

## Estrutura

```
programs/message/src/
  lib.rs                       # declara o programa: initialize + set_message
  state.rs                     # conta Message { authority, content: String(max 200) }
  constants.rs                 # seed do PDA, MAX_CONTENT_LEN
  error.rs                     # Unauthorized, MessageTooLong
  instructions/
    initialize.rs              # cria o PDA, content = ""
    set_message.rs             # grava o conteudo (has_one = authority)
  tests/test_initialize.rs     # teste litesvm: initialize -> set_message
app/interact.ts                # client devnet: initialize + set_message
```

## Como rodar

```bash
anchor build
cargo test                              # initialize -> set_message via litesvm
anchor deploy --provider.cluster devnet
ANCHOR_PROVIDER_URL=https://api.devnet.solana.com \
ANCHOR_WALLET=~/.config/solana/id.json \
yarn ts-node app/interact.ts
```

## Toolchain

- solana-cli 3.1.10 (Agave)
- anchor-cli 1.1.2 / anchor-lang 1.1.2
- teste com litesvm 0.10
