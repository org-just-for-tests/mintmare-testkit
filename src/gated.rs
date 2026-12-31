use crate::{Token, Trouble};
use soroban_sdk::{testutils::IssuerFlags, Env};

impl Token {
    /// The built-in asset contract whose issuer must approve each holder. People made with
    /// [`Token::account`] are approved. Your contract is not, so a deposit fails with error 11.
    pub fn gated(e: &Env) -> Token {
        let flags = [IssuerFlags::RequiredFlag, IssuerFlags::RevocableFlag];
        Token::asset(e, &flags, Trouble::None)
    }
}
