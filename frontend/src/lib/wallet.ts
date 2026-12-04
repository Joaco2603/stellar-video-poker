import {
  getAddress,
  getNetworkDetails,
  isConnected,
  requestAccess,
  signTransaction,
} from "@stellar/freighter-api";
import { NETWORK_PASSPHRASE } from "./config";

export class WalletError extends Error {}

export async function isFreighterInstalled(): Promise<boolean> {
  const result = await isConnected();
  return !result.error && result.isConnected;
}

/** Address already shared with this site, without prompting the user. */
export async function getAuthorizedAddress(): Promise<string | null> {
  const result = await getAddress();
  return result.error || !result.address ? null : result.address;
}

export async function connectWallet(): Promise<string> {
  if (!(await isFreighterInstalled())) {
    throw new WalletError(
      "Freighter is not installed. Get it at freighter.app and come back.",
    );
  }
  const access = await requestAccess();
  if (access.error) throw new WalletError(access.error.message);

  const network = await getNetworkDetails();
  if (!network.error && network.networkPassphrase !== NETWORK_PASSPHRASE) {
    throw new WalletError("Switch Freighter to Testnet to play.");
  }
  return access.address;
}

/** Signer compatible with the generated contract client. */
export async function signWithFreighter(
  xdr: string,
  opts?: { networkPassphrase?: string; address?: string },
) {
  const result = await signTransaction(xdr, {
    networkPassphrase: opts?.networkPassphrase ?? NETWORK_PASSPHRASE,
    address: opts?.address,
  });
  if (result.error) throw new WalletError(result.error.message);
  return { signedTxXdr: result.signedTxXdr, signerAddress: result.signerAddress };
}
