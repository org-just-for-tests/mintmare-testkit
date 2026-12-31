use crate::{Token, Trouble};
use oddcoin::Behaviour;
use soroban_sdk::Env;

impl Token {
    /// A token whose balances grow on their own: call [`Token::grow`] on your contract after the
    /// deposit. Rare in real life: it takes someone accepting a custom token.
    pub fn grows(e: &Env) -> Token {
        Token::odd_coin(e, "GROWS", Behaviour::Normal, 7, Trouble::Grow)
    }
}
