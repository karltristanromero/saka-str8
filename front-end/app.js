import {
  Server,
  TransactionBuilder,
  Networks,
  Operation,
  xdr
} from "https://cdn.jsdelivr.net/npm/@stellar/stellar-sdk/+esm";

import { CONTRACT_ID, RPC_URL, NETWORK_PASSPHRASE } from "./config.js";

const server = new Server(RPC_URL);
let publicKey = null; // Connected wallet address

document.addEventListener("DOMContentLoaded", () => {
  const connectBtn = document.getElementById("connectWallet");
  const createBtn = document.getElementById("createOrderBtn");
  const confirmBtn = document.getElementById("confirmDeliveryBtn");
  const getBtn = document.getElementById("getOrderBtn");

  connectBtn.onclick = connectWallet;
  createBtn.onclick = createOrder;
  confirmBtn.onclick = confirmDelivery;
  getBtn.onclick = getOrder;
});

// ------------------ FUNCTIONS ------------------

// Connect Freighter Wallet
async function connectWallet() {
  if (window.freighterApi) {
    publicKey = await window.freighterApi.getPublicKey();
    document.getElementById("walletAddress").textContent = `Connected: ${publicKey}`;
    alert("Freighter wallet connected!");
  } else {
    alert("Freighter wallet not found. Install Freighter extension and refresh the page.");
  }
}

// Helper: convert number to XDR Int64 (u64) for Soroban
function toScValU64(num) {
  return xdr.ScVal.scvU64(xdr.Uint64.fromString(num.toString()));
}

// Helper: convert number to XDR Int128 (i128) for Soroban
function toScValI128(num) {
  return xdr.ScVal.scvI128(xdr.Int128.fromString(num.toString()));
}

// CREATE ORDER
async function createOrder() {
  if (!publicKey) return alert("Connect wallet first!");

  const orderId = Number(document.getElementById("orderId").value);
  const farmer = document.getElementById("farmer").value;
  const amount = Number(document.getElementById("amount").value);

  const account = await server.getAccount(publicKey);

  const tx = new TransactionBuilder(account, {
    fee: "100",
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(Operation.invokeHostFunction({
      function: `${CONTRACT_ID}::create_order`,
      args: [
        toScValU64(orderId),
        xdr.ScVal.scvSymbol(publicKey), // buyer as string
        xdr.ScVal.scvSymbol(farmer),    // farmer as string
        toScValI128(amount),
      ]
    }))
    .setTimeout(30)
    .build();

  try {
    const signed = await window.freighterApi.signTransaction(tx.toXDR());
    const result = await server.submitTransaction(signed);
    console.log(result);
    alert("Order created via Freighter!");
  } catch (e) {
    console.error(e);
    alert("Transaction failed! Check console for details.");
  }
}

// CONFIRM DELIVERY
async function confirmDelivery() {
  if (!publicKey) return alert("Connect wallet first!");

  const orderId = Number(document.getElementById("confirmOrderId").value);
  const account = await server.getAccount(publicKey);

  const tx = new TransactionBuilder(account, {
    fee: "100",
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(Operation.invokeHostFunction({
      function: `${CONTRACT_ID}::confirm_delivery`,
      args: [
        toScValU64(orderId),
        xdr.ScVal.scvSymbol(publicKey), // buyer as string
      ]
    }))
    .setTimeout(30)
    .build();

  try {
    const signed = await window.freighterApi.signTransaction(tx.toXDR());
    const result = await server.submitTransaction(signed);
    console.log(result);
    alert("Delivery confirmed via Freighter!");
  } catch (e) {
    console.error(e);
    alert("Transaction failed! Check console for details.");
  }
}

// GET ORDER
async function getOrder() {
  const orderId = Number(document.getElementById("getOrderId").value);

  try {
    const result = await server.simulateTransaction(
      Operation.invokeHostFunction({
        function: `${CONTRACT_ID}::get_order`,
        args: [toScValU64(orderId)],
      })
    );

    document.getElementById("output").textContent =
      JSON.stringify(result, null, 2);
  } catch (e) {
    console.error(e);
    alert("Fetch failed! Check console for details.");
  }
}