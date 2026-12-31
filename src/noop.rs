use crate::{Token, Trouble};
use oddcoin::Behaviour;
use soroban_sdk::Env;

impl Token {
    /// A token whose transfers say OK and move nothing. Rare in real life: it takes someone
    /// accepting a custom token.
    pub fn noop(e: &Env) -> Token {
        Token::odd_coin(e, "NOOP", Behaviour::Noop, 7, Trouble::None)
    }
}
