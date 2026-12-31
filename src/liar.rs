use crate::{Token, Trouble};
use oddcoin::Behaviour;
use soroban_sdk::Env;

impl Token {
    /// A token that works until `start_trouble`, then says OK and moves nothing until
    /// `end_trouble`. Rare in real life: it takes someone accepting a custom token.
    pub fn liar(e: &Env) -> Token {
        Token::odd_coin(e, "LIAR", Behaviour::Normal, 7, Trouble::Lie)
    }
}
