use solana_address::Address;

use crate::generated::programs::SAPHIRE_ID;

/// Derives the Config PDA.
pub fn config() -> (Address, u8) {
    Address::find_program_address(&[b"config"], &SAPHIRE_ID)
}

/// Derives the Operator PDA.
pub fn operator(operator: &Address) -> (Address, u8) {
    Address::find_program_address(&[b"operator", operator.as_ref()], &SAPHIRE_ID)
}

/// Derives the Reserve PDA.
pub fn reserve(market: &Address) -> (Address, u8) {
    Address::find_program_address(&[b"reserve", market.as_ref()], &SAPHIRE_ID)
}

/// Derives the fixing PDA.
pub fn fixing(
    market: &Address,
    period_start: i64,
    period_end: i64,
) -> (Address, u8) {
    Address::find_program_address(
        &[
            b"fixing",
            market.as_ref(),
            &period_start.to_le_bytes(),
            &period_end.to_le_bytes(),
        ],
        &SAPHIRE_ID,
    )
}

/// Derives the market PDA.
pub fn market(
    settlement_mint: &Address,
    benchmark_id: u8,
    start_offset_months: u8,
    tenor_months: u8,
) -> (Address, u8) {
    Address::find_program_address(
        &[
            b"market",
            &benchmark_id.to_le_bytes(),
            settlement_mint.as_ref(),
            &start_offset_months.to_le_bytes(),
            &tenor_months.to_le_bytes(),
        ],
        &SAPHIRE_ID,
    )
}

/// Derives the position PDA.
pub fn position(
    market: &Address,
    trader: &Address,
    position_count: u64,
) -> (Address, u8) {
    Address::find_program_address(
        &[
            b"position",
            market.as_ref(),
            trader.as_ref(),
            &position_count.to_le_bytes(),
        ],
        &SAPHIRE_ID,
    )
}

/// Derives the quote PDA.
pub fn quote(market: &Address) -> (Address, u8) {
    Address::find_program_address(&[b"quote", market.as_ref()], &SAPHIRE_ID)
}

/// Derives the margin PDA.
pub fn margin(
    market: &Address,
    trader: &Address,
) -> (Address, u8) {
    Address::find_program_address(&[b"margin", market.as_ref(), trader.as_ref()], &SAPHIRE_ID)
}

/// Derives the eligibility PDA.
pub fn eligibility(
    market: &Address,
    trader: &Address,
) -> (Address, u8) {
    Address::find_program_address(
        &[b"eligible", market.as_ref(), trader.as_ref()],
        &SAPHIRE_ID,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_pda_is_deterministic() {
        let (first, first_bump) = config();
        let (second, second_bump) = config();

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_operator_pda_is_deterministic() {
        let operator_key = Address::new_unique();

        let (first, first_bump) = operator(&operator_key);
        let (second, second_bump) = operator(&operator_key);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_reserve_pda_is_deterministic() {
        let market_key = Address::new_unique();

        let (first, first_bump) = reserve(&market_key);
        let (second, second_bump) = reserve(&market_key);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_fixing_pda_is_deterministic() {
        let market_key = Address::new_unique();
        const PERIOD_START: i64 = 1_800_000_000;
        const PERIOD_END: i64 = 1_900_000_000;

        let (first, first_bump) = fixing(&market_key, PERIOD_START, PERIOD_END);
        let (second, second_bump) = fixing(&market_key, PERIOD_START, PERIOD_END);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_market_pda_is_deterministic() {
        let settlemint_mint = Address::new_unique();

        let (first, first_bump) = market(&settlemint_mint, 1, 3, 6);
        let (second, second_bump) = market(&settlemint_mint, 1, 3, 6);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_position_pda_is_deterministic() {
        let market_key = Address::new_unique();
        let trader_key = Address::new_unique();

        let (first, first_bump) = position(&market_key, &trader_key, 0);
        let (second, second_bump) = position(&market_key, &trader_key, 0);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_quote_pda_is_deterministic() {
        let market_key = Address::new_unique();

        let (first, first_bump) = quote(&market_key);
        let (second, second_bump) = quote(&market_key);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_margin_pda_is_deterministic() {
        let market_key = Address::new_unique();
        let trader_key = Address::new_unique();

        let (first, first_bump) = margin(&market_key, &trader_key);
        let (second, second_bump) = margin(&market_key, &trader_key);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }

    #[test]
    fn test_trader_pda_is_deterministic() {
        let market_key = Address::new_unique();
        let trader_key = Address::new_unique();

        let (first, first_bump) = eligibility(&market_key, &trader_key);
        let (second, second_bump) = eligibility(&market_key, &trader_key);

        assert_eq!(first, second);
        assert_eq!(first_bump, second_bump);
    }
}
