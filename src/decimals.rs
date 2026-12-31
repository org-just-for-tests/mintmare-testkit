use crate::{Token, Trouble};
use oddcoin::Behaviour;
use soroban_sdk::Env;

impl Token {
    /// A normal custom token with `places` decimals. The set uses 0 and 18: try an amount that does
    /// not split evenly.
    pub fn decimals(e: &Env, places: u32) -> Token {
        Token::odd_coin(e, "DECIMALS", Behaviour::Normal, places, Trouble::None)
    }
}
