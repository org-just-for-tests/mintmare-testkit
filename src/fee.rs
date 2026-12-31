use crate::{Token, Trouble};
use oddcoin::Behaviour;
use soroban_sdk::Env;

impl Token {
    /// A token that keeps 1% of every transfer, so less arrives than was sent. Rare in real life:
    /// it takes someone accepting a custom token.
    pub fn fee(e: &Env) -> Token {
        Token::odd_coin(e, "FEE", Behaviour::Fee(100), 7, Trouble::None)
    }
}
