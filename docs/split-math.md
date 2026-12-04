# Split Math Engine Documentation

## Overview
The split math engine provides zero-drift currency splitting with support for 6 major currencies (USD, EUR, GBP, JPY, NGN, INR). It handles both equal and proportional splits with precise penny balancing algorithms.

## Penny Balancing Algorithm
Our algorithm ensures no cents are lost during splitting through:
1. **Dynamic rounding** - Alternates between floor/ceil rounding for fractional cents
2. **Currency-specific handling** - Special treatment for JPY (integer-only) and others
3. **Weighted distribution** - Proportional allocation based on item ownership

Example: $10 split 3 ways → [3.33, 3.33, 3.34]

## Proportional Tax Weighting
When calculating splits with taxes and fees:
- Taxes are distributed proportionally to item subtotals
- Service fees are split equally among all participants
- Tips are allocated based on item ownership percentages

Example:
- $90 steak (75% of bill) → 75% of tax/fee
- $30 pasta (25% of bill) → 25% of tax/fee

## Implementation Details
- Uses IEEE 754 floating point with special handling for JPY
- Maintains precision through careful rounding strategies
- Supports both equal and proportional splitting patterns

## API Reference
See JSDoc comments in `src/utils/splitMath.ts` for detailed function specifications.