import { describe, it, expect } from 'vitest';
import {
  quotePollarOnRamp,
  buildStellarMemoText,
  mapStellarError,
  createRoomStellarVault,
  SOROBAN_ESCROW_CONTRACT_ID,
} from './pollarStellar';

describe('Pollar & Stellar integration helpers', () => {
  it('quotes multi-currency fiat to USDC conversion with transparent fees', () => {
    const usdQuote = quotePollarOnRamp(100, 'USD');
    expect(usdQuote.fiatAmount).toBe(100);
    expect(usdQuote.pollarFeeUsdc).toBe(0.5);
    expect(usdQuote.usdcAmount).toBe(99.5);
    expect(usdQuote.stellarNetworkFeeUsdc).toBe(0.00001);

    const ngnQuote = quotePollarOnRamp(10000, 'NGN');
    expect(ngnQuote.usdcAmount).toBeGreaterThan(6);
    expect(ngnQuote.provider).toContain('Stellar');
  });

  it('builds Stellar Memo.text strings strictly within 28 bytes', () => {
    const memo = buildStellarMemoText('IPIN-RAMP', 'VeryLongParticipantName123456789');
    expect(new TextEncoder().encode(memo).length).toBeLessThanOrEqual(28);
    expect(memo.startsWith('IPIN-RAMP:')).toBe(true);
  });

  it('maps raw Horizon error codes into human-readable UX messages', () => {
    expect(mapStellarError(new Error('tx_failed: op_underfunded'))).toContain('Insufficient Testnet XLM');
    expect(mapStellarError(new Error('op_no_destination'))).toContain('not yet activated');
    expect(mapStellarError(new Error('User declined signature'))).toContain('cancelled');
  });

  it('creates a valid Stellar G-address vault for a split room', () => {
    const vault = createRoomStellarVault({
      vendorName: 'Test Kitchen',
      bankName: 'OPay',
      accountNumber: '9136447931',
      accountName: 'IBRAHIM S.',
    });
    expect(vault.vaultAddress.startsWith('G')).toBe(true);
    expect(vault.vaultAddress.length).toBe(56);
    expect(vault.network).toBe('testnet');
    expect(vault.offRampStatus).toBe('POOLING');
  });

  it('exposes the deployed Stellar Testnet Soroban escrow contract ID', () => {
    expect(SOROBAN_ESCROW_CONTRACT_ID.startsWith('C')).toBe(true);
    expect(SOROBAN_ESCROW_CONTRACT_ID.length).toBe(56);
  });
});
