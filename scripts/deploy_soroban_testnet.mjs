import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {
  Address,
  BASE_FEE,
  Keypair,
  Networks,
  Operation,
  TransactionBuilder,
  rpc,
} from '@stellar/stellar-sdk';

const RPC_URL = 'https://soroban-testnet.stellar.org';
const FRIENDBOT_URL = 'https://friendbot.stellar.org';
const WASM_PATH = path.resolve(
  'contracts/escrow/target/wasm32-unknown-unknown/release/ipin_escrow.wasm'
);

async function deploy() {
  if (!fs.existsSync(WASM_PATH)) {
    throw new Error(`Compiled WASM not found at ${WASM_PATH}. Run cargo build --target wasm32-unknown-unknown --release first.`);
  }

  const server = new rpc.Server(RPC_URL);
  const wasm = fs.readFileSync(WASM_PATH);
  const wasmHash = crypto.createHash('sha256').update(wasm).digest();

  const deployerKp = process.env.STELLAR_DEPLOYER_SECRET
    ? Keypair.fromSecret(process.env.STELLAR_DEPLOYER_SECRET)
    : Keypair.random();

  console.log('Deployer Public Key:', deployerKp.publicKey());

  if (!process.env.STELLAR_DEPLOYER_SECRET) {
    console.log('Funding ephemeral Testnet deployer via Friendbot...');
    const fbRes = await fetch(`${FRIENDBOT_URL}?addr=${deployerKp.publicKey()}`);
    if (!fbRes.ok) {
      throw new Error(`Friendbot funding failed: ${fbRes.status} ${await fbRes.text()}`);
    }
    await fbRes.json();
  }

  // Step 1: Upload Contract WASM
  console.log('Uploading WASM binary (', wasm.length, 'bytes, sha256:', wasmHash.toString('hex'), ')...');
  let account = await server.getAccount(deployerKp.publicKey());

  const uploadTx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: Networks.TESTNET,
  })
    .addOperation(Operation.uploadContractWasm({ wasm }))
    .setTimeout(60)
    .build();

  const preparedUpload = await server.prepareTransaction(uploadTx);
  preparedUpload.sign(deployerKp);
  const uploadSend = await server.sendTransaction(preparedUpload);
  if (uploadSend.status === 'ERROR') {
    throw new Error(`Upload send failed: ${JSON.stringify(uploadSend)}`);
  }

  const uploadResult = await server.pollTransaction(uploadSend.hash, { attempts: 30 });
  if (uploadResult.status !== rpc.Api.GetTransactionStatus.SUCCESS) {
    throw new Error(`Upload failed with status ${uploadResult.status}`);
  }
  console.log('WASM uploaded! Tx:', uploadSend.hash);

  // Step 2: Instantiate Custom Contract
  account = await server.getAccount(deployerKp.publicKey());
  const deployTx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: Networks.TESTNET,
  })
    .addOperation(
      Operation.createCustomContract({
        address: new Address(deployerKp.publicKey()),
        wasmHash,
      })
    )
    .setTimeout(60)
    .build();

  const preparedDeploy = await server.prepareTransaction(deployTx);
  preparedDeploy.sign(deployerKp);
  const deploySend = await server.sendTransaction(preparedDeploy);
  if (deploySend.status === 'ERROR') {
    throw new Error(`Deploy send failed: ${JSON.stringify(deploySend)}`);
  }

  const deployResult = await server.pollTransaction(deploySend.hash, { attempts: 30 });
  if (deployResult.status !== rpc.Api.GetTransactionStatus.SUCCESS) {
    throw new Error(`Contract deploy failed with status ${deployResult.status}`);
  }

  const contractId = deployResult.returnValue
    ? Address.fromScVal(deployResult.returnValue).toString()
    : '';

  console.log('CONTRACT_ID=' + contractId);
  console.log('UPLOAD_TX=' + uploadSend.hash);
  console.log('DEPLOY_TX=' + deploySend.hash);
  console.log('WASM_HASH=' + wasmHash.toString('hex'));
  console.log('EXPLORER_URL=https://stellar.expert/explorer/testnet/contract/' + contractId);
}

deploy().catch((err) => {
  console.error('Deployment error:', err);
  process.exit(1);
});
