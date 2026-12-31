use crate::{Token, Trouble};
use oddcoin::Behaviour;
use soroban_sdk::Env;

impl Token {
    /// A token that works until `start_trouble`, then crashes on every transfer until
    /// `end_trouble`. Rare in real life: it takes someone accepting a custom token.
    pub fn trap(e: &Env) -> Token {
        Token::odd_coin(e, "TRAP", Behaviour::Normal, 7, Trouble::Trap)
    }
}
